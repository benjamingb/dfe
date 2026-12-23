use crate::{
    domain::*,
    fx::{self, ExternalError, Transaction},
};

#[derive(Debug)]
pub enum AddProductError {
    CartNotFound,
    ProductNotFound,
    Domain(CartError),
    Db(ExternalError),
}
#[derive(Debug)]
pub enum ApplyCouponError {
    CartNotFound,
    UnknownCoupon,
    Domain(CartError),
    Db(ExternalError),
}
#[derive(Debug)]
pub enum CheckoutError {
    CartNotFound,
    ProductNotFound,
    Domain(OrderError),
    Db(ExternalError),
}

#[cfg(feature = "postgres")]
#[derive(Debug)]
pub enum PgAddProductError {
    CartNotFound, ProductNotFound, Domain(CartError), Db(sqlx::Error),
}

pub mod cart {
    use super::*;
    #[cfg(feature = "postgres")]
    pub async fn add_product_postgres(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        cart_id: CartId,
        product_id: ProductId,
        quantity: Quantity,
    ) -> Result<Cart, PgAddProductError> {
        let mut cart = crate::postgres::get_cart(tx, cart_id).await.map_err(PgAddProductError::Db)?
            .ok_or(PgAddProductError::CartNotFound)?;
        let product = crate::postgres::get_product(tx, product_id).await.map_err(PgAddProductError::Db)?
            .ok_or(PgAddProductError::ProductNotFound)?;
        cart.add_product(product.id(), quantity, product.stock).map_err(PgAddProductError::Domain)?;
        Ok(cart)
    }
    pub fn add_product(
        tx: &mut Transaction,
        cart_id: CartId,
        product_id: ProductId,
        quantity: Quantity,
    ) -> Result<Cart, AddProductError> {
        let mut cart = fx::db::get_cart(tx, cart_id)
            .map_err(AddProductError::Db)?
            .ok_or(AddProductError::CartNotFound)?;
        let product = fx::db::get_product(tx, product_id)
            .map_err(AddProductError::Db)?
            .ok_or(AddProductError::ProductNotFound)?;
        cart.add_product(product.id(), quantity, product.stock)
            .map_err(AddProductError::Domain)?;
        Ok(cart)
    }
    pub fn apply_coupon(
        tx: &mut Transaction,
        cart_id: CartId,
        code: &str,
    ) -> Result<Cart, ApplyCouponError> {
        if code.trim().is_empty() {
            return Err(ApplyCouponError::UnknownCoupon);
        }
        let mut cart = fx::db::get_cart(tx, cart_id)
            .map_err(ApplyCouponError::Db)?
            .ok_or(ApplyCouponError::CartNotFound)?;
        let coupon = fx::db::find_coupon(tx, code)
            .map_err(ApplyCouponError::Db)?
            .ok_or(ApplyCouponError::UnknownCoupon)?;
        cart.apply_coupon(coupon)
            .map_err(ApplyCouponError::Domain)?;
        Ok(cart)
    }
    pub fn eligible_promotions(
        tx: &Transaction,
        cart_id: CartId,
    ) -> Result<Vec<Coupon>, ApplyCouponError> {
        let cart = fx::db::get_cart(tx, cart_id)
            .map_err(ApplyCouponError::Db)?
            .ok_or(ApplyCouponError::CartNotFound)?;
        Ok(fx::db::coupons(tx)
            .map_err(ApplyCouponError::Db)?
            .into_iter()
            .filter(|coupon| {
                !cart.items.is_empty() && coupon.active && (1..=100).contains(&coupon.percent)
            })
            .collect())
    }
    pub fn checkout(
        tx: &mut Transaction,
        cart_id: CartId,
        order_id: OrderId,
    ) -> Result<Order, CheckoutError> {
        let cart = fx::db::get_cart(tx, cart_id)
            .map_err(CheckoutError::Db)?
            .ok_or(CheckoutError::CartNotFound)?;
        let mut prices = Vec::new();
        for item in &cart.items {
            let product = fx::db::get_product(tx, item.product_id)
                .map_err(CheckoutError::Db)?
                .ok_or(CheckoutError::ProductNotFound)?;
            prices.push((product.id, product.unit_price_cents));
        }
        Order::from_cart(order_id, &cart, &prices).map_err(CheckoutError::Domain)
    }
    pub fn calculate_total(
        cart: &Cart,
        prices: &[(ProductId, u64)],
        order_id: OrderId,
    ) -> Result<Order, OrderError> {
        Order::from_cart(order_id, cart, prices)
    }
}
