use crate::{
    domain::*,
    flows::{self, AddProductError, ApplyCouponError, CheckoutError},
    fx::{self, ExternalError, PendingEvent, Store},
};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContext {
    pub user_id: UserId,
    pub request_id: Uuid,
    pub locale: String,
    pub trace_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantContext {
    pub tenant_id: u64,
    pub currency: String,
    pub timezone: String,
}
pub fn request_context(user_id: UserId, locale: &str, trace_id: Option<String>) -> RequestContext {
    RequestContext { user_id, request_id: Uuid::new_v4(), locale: locale.into(), trace_id }
}
#[derive(Debug)]
pub enum ApiError {
    BadRequest,
    AddProduct(AddProductError),
    ApplyCoupon(ApplyCouponError),
    Checkout(CheckoutError),
    Database(ExternalError),
    Forbidden,
}
impl ApiError {
    pub fn http_status(&self) -> u16 {
        match self {
            Self::BadRequest => 400,
            Self::Forbidden => 403,
            Self::AddProduct(AddProductError::Domain(CartError::InvalidQuantity)) => 422,
            Self::AddProduct(AddProductError::Domain(CartError::InsufficientStock)) => 409,
            Self::AddProduct(AddProductError::CartNotFound | AddProductError::ProductNotFound) => {
                404
            }
            _ => 500,
        }
    }
    pub fn grpc_code(&self) -> &'static str {
        match self.http_status() {
            400 => "INVALID_ARGUMENT",
            403 => "PERMISSION_DENIED",
            404 => "NOT_FOUND",
            409 => "FAILED_PRECONDITION",
            422 => "INVALID_ARGUMENT",
            _ => "INTERNAL",
        }
    }
}

pub fn health() -> &'static str {
    "ok"
}
pub fn get_cart(store: &Store, id: CartId) -> Result<Option<Cart>, ApiError> {
    fx::db::get_cart(&store.begin(), id).map_err(ApiError::Database)
}
pub fn list_active_products(store: &Store) -> Result<Vec<Product>, ApiError> {
    fx::db::active_products(&store.begin()).map_err(ApiError::Database)
}
pub fn touch_updated_at(store: &Store, value: u64) -> Result<(), ApiError> {
    let mut tx = store.begin();
    fx::db::touch_updated_at(&mut tx, value).map_err(ApiError::Database)?;
    tx.commit().map_err(ApiError::Database)
}
pub fn post_cart_item(
    store: &Store,
    cart_id: CartId,
    product_id: ProductId,
    quantity: u32,
) -> Result<Cart, ApiError> {
    let quantity = Quantity::try_new(quantity).map_err(|_| ApiError::BadRequest)?;
    let mut tx = store.begin();
    let cart = flows::cart::add_product(&mut tx, cart_id, product_id, quantity)
        .map_err(ApiError::AddProduct)?;
    fx::db::update_cart(&mut tx, &cart).map_err(ApiError::Database)?;
    tx.commit().map_err(ApiError::Database)?;
    if let Err(error) = fx::cache::invalidate_cart(store, cart.id) {
        eprintln!("cache invalidation failed: {error}");
    }
    if let Err(error) = fx::events::publish_cart_updated(store, cart.id) {
        eprintln!("cart event failed: {error}");
    }
    Ok(cart)
}
pub fn post_coupon(store: &Store, cart_id: CartId, code: &str) -> Result<Cart, ApiError> {
    let mut tx = store.begin();
    let cart = flows::cart::apply_coupon(&mut tx, cart_id, code).map_err(ApiError::ApplyCoupon)?;
    fx::db::update_cart(&mut tx, &cart).map_err(ApiError::Database)?;
    tx.commit().map_err(ApiError::Database)?;
    Ok(cart)
}
pub fn eligible_promotions(store: &Store, cart_id: CartId) -> Result<Vec<Coupon>, ApiError> {
    flows::cart::eligible_promotions(&store.begin(), cart_id).map_err(ApiError::ApplyCoupon)
}
pub fn scoped_cart(
    store: &Store,
    context: &RequestContext,
    id: CartId,
) -> Result<Option<Cart>, ApiError> {
    let tx = store.begin();
    fx::db::get_cart_for_customer(&tx, id, CustomerId(context.user_id.0))
        .map_err(ApiError::Database)?
        .map(Some)
        .ok_or(ApiError::Forbidden)
}

pub mod actions {
    use super::*;
    #[derive(Debug)]
    pub enum CheckoutActionError {
        Checkout(CheckoutError),
        Database(ExternalError),
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct AfterCommit {
        pub order_id: OrderId,
        pub failures: Vec<&'static str>,
    }

    pub fn execute_checkout(
        store: &Store,
        cart_id: CartId,
        order_id: OrderId,
        customer_email: &str,
    ) -> Result<(Order, Vec<&'static str>), CheckoutActionError> {
        let mut tx = store.begin();
        let order = flows::cart::checkout(&mut tx, cart_id, order_id)
            .map_err(CheckoutActionError::Checkout)?;
        fx::db::insert_order(&mut tx, &order).map_err(CheckoutActionError::Database)?;
        tx.commit().map_err(CheckoutActionError::Database)?;
        let mut failures = Vec::new();
        if let Err(error) = fx::payments::charge(store, &order, &format!("order-{}", order.id.0)) {
            eprintln!("payment failed: {error}");
            failures.push("payment");
        }
        if let Err(error) = fx::events::publish_order_created(store, &order) {
            eprintln!("event publication failed: {error}");
            failures.push("event");
        }
        if let Err(error) = fx::notifications::send_order_email(store, customer_email, &order) {
            eprintln!("notification failed: {error}");
            failures.push("notification");
        }
        Ok((order, failures))
    }
    pub fn save_with_outbox(
        store: &Store,
        cart_id: CartId,
        order_id: OrderId,
        event_id: u64,
    ) -> Result<Order, CheckoutActionError> {
        let mut tx = store.begin();
        let order = flows::cart::checkout(&mut tx, cart_id, order_id)
            .map_err(CheckoutActionError::Checkout)?;
        fx::db::insert_order(&mut tx, &order).map_err(CheckoutActionError::Database)?;
        fx::db::queue_event(
            &mut tx,
            PendingEvent {
                id: event_id,
                order_id: order.id.0,
            },
        )
        .map_err(CheckoutActionError::Database)?;
        tx.commit().map_err(CheckoutActionError::Database)?;
        Ok(order)
    }
    pub fn publish_pending(store: &Store) -> Result<usize, ExternalError> {
        let events = fx::db::pending(store)?;
        let mut sent = 0;
        for event in events {
            fx::events::publish_pending(store, &event)?;
            fx::db::mark_sent(store, event.id)?;
            sent += 1;
        }
        Ok(sent)
    }
}

pub mod http {
    use super::*;
    pub fn checkout(
        store: &Store,
        cart_id: CartId,
        order_id: OrderId,
        email: &str,
    ) -> Result<(Order, Vec<&'static str>), actions::CheckoutActionError> {
        actions::execute_checkout(store, cart_id, order_id, email)
    }
}
pub mod grpc {
    use super::*;
    pub fn checkout(
        store: &Store,
        cart_id: CartId,
        order_id: OrderId,
        email: &str,
    ) -> Result<(Order, Vec<&'static str>), actions::CheckoutActionError> {
        actions::execute_checkout(store, cart_id, order_id, email)
    }
}
