use crate::{
    api,
    domain::*,
    flows,
    fx::{ExternalError, Store},
};
use uuid::Uuid;

fn setup() -> Store {
    let store = Store::default();
    let mut state = store.0.lock().unwrap();
    state.carts.insert(
        CartId(1),
        Cart {
            id: CartId(1),
            customer_id: CustomerId(2),
            items: vec![],
            coupon: None,
        },
    );
    state.products.insert(
        ProductId(3),
        Product {
            id: ProductId(3),
            stock: 10,
            active: true,
            unit_price_cents: 101,
        },
    );
    state.coupons.insert(
        "SAVE".into(),
        Coupon {
            code: "SAVE".into(),
            percent: 10,
            active: true,
        },
    );
    drop(state);
    store
}

#[test]
fn pure_rules_and_stock_rejection() {
    let store = setup();
    assert!(matches!(Quantity::try_new(0), Err(QuantityError::Invalid)));
    assert!(matches!(
        Quantity::try_new(100),
        Err(QuantityError::Invalid)
    ));
    assert_eq!(Quantity::try_new(99).unwrap().as_inner(), 99);
    let cart = api::post_cart_item(&store, CartId(1), ProductId(3), 3).unwrap();
    assert_eq!(cart.items[0].quantity.as_inner(), 3);
    assert!(matches!(
        api::post_cart_item(&store, CartId(1), ProductId(3), 8),
        Err(api::ApiError::AddProduct(flows::AddProductError::Domain(
            CartError::InsufficientStock
        )))
    ));
    assert_eq!(
        api::get_cart(&store, CartId(1)).unwrap().unwrap().items[0]
            .quantity
            .as_inner(),
        3
    );
}

#[test]
fn read_paths_and_coupon_are_distinct() {
    let store = setup();
    assert_eq!(api::health(), "ok");
    assert_eq!(api::list_active_products(&store).unwrap().len(), 1);
    assert!(api::eligible_promotions(&store, CartId(1))
        .unwrap()
        .is_empty());
    assert!(matches!(
        api::post_coupon(&store, CartId(1), "SAVE"),
        Err(api::ApiError::ApplyCoupon(flows::ApplyCouponError::Domain(
            CartError::EmptyCart
        )))
    ));
    api::post_cart_item(&store, CartId(1), ProductId(3), 2).unwrap();
    assert_eq!(
        api::eligible_promotions(&store, CartId(1)).unwrap().len(),
        1
    );
    api::post_coupon(&store, CartId(1), "SAVE").unwrap();
    assert_eq!(
        api::get_cart(&store, CartId(1))
            .unwrap()
            .unwrap()
            .coupon
            .unwrap()
            .percent,
        10
    );
    api::touch_updated_at(&store, 42).unwrap();
    assert_eq!(store.state().updated_at, 42);
}

#[test]
fn checkout_persists_before_effects_and_keeps_failures_visible() {
    let store = setup();
    api::post_cart_item(&store, CartId(1), ProductId(3), 3).unwrap();
    api::post_coupon(&store, CartId(1), "SAVE").unwrap();
    let cart = api::get_cart(&store, CartId(1)).unwrap().unwrap();
    assert_eq!(
        flows::cart::calculate_total(&cart, &[(ProductId(3), 101)], OrderId(9))
            .unwrap()
            .total_cents,
        273
    );
    store.0.lock().unwrap().failures.insert("payment");
    let (order, failures) =
        api::http::checkout(&store, CartId(1), OrderId(9), "customer@example.test").unwrap();
    assert_eq!(order.total_cents, 273);
    assert_eq!(failures, ["payment"]);
    assert!(store.state().orders.contains_key(&9));
    assert_eq!(store.state().published, [9]);
    assert_eq!(store.state().notified, [9]);
    assert!(store.state().charged.is_empty());
    store.0.lock().unwrap().failures.remove("payment");
    crate::fx::payments::charge(&store, &order, "order-9").unwrap();
    crate::fx::payments::charge(&store, &order, "order-9").unwrap();
    assert_eq!(store.state().charged.len(), 1);
}

#[test]
fn writes_and_outbox_share_the_transaction_and_duplicate_delivery_is_visible() {
    let store = setup();
    api::post_cart_item(&store, CartId(1), ProductId(3), 1).unwrap();
    store.0.lock().unwrap().failures.insert("queue_event");
    assert!(api::actions::save_with_outbox(&store, CartId(1), OrderId(9), 1).is_err());
    assert!(!store.state().orders.contains_key(&9));
    store.0.lock().unwrap().failures.remove("queue_event");
    api::actions::save_with_outbox(&store, CartId(1), OrderId(9), 1).unwrap();
    store.0.lock().unwrap().failures.insert("mark_sent");
    assert!(api::actions::publish_pending(&store).is_err());
    store.0.lock().unwrap().failures.remove("mark_sent");
    assert_eq!(api::actions::publish_pending(&store).unwrap(), 1);
    assert_eq!(store.state().published, [9, 9]);
    assert_eq!(api::actions::publish_pending(&store).unwrap(), 0);
}

#[test]
fn context_checks_ownership_and_transport_maps_errors() {
    let store = setup();
    let context = api::RequestContext {
        user_id: UserId(8),
        request_id: Uuid::nil(),
        locale: "en".into(),
        trace_id: None,
    };
    assert!(matches!(
        api::scoped_cart(&store, &context, CartId(1)),
        Err(api::ApiError::Forbidden)
    ));
    assert_eq!(api::request_context(UserId(8), "en", None).request_id.get_version_num(), 4);
    let error =
        api::ApiError::AddProduct(flows::AddProductError::Domain(CartError::InsufficientStock));
    assert_eq!(error.http_status(), 409);
    assert_eq!(error.grpc_code(), "FAILED_PRECONDITION");
    assert_eq!(ExternalError("failure").to_string(), "failure");
}
