// Sketch. The flow returns the order without persisting it.
// API saves the order and coordinates payment and notification.

use crate::domain::{CartId, Order, OrderError, OrderId};
use crate::fx::db;

#[derive(Debug)]
pub enum CheckoutError {
    CartNotFound,
    Domain(OrderError),
    Db(&'static str),
}

pub async fn checkout(
    tx: &mut (),
    cart_id: CartId,
    order_id: OrderId,
) -> Result<Order, CheckoutError> {
    let cart = db::get_cart(tx, cart_id)
        .await
        .map_err(CheckoutError::Db)?
        .ok_or(CheckoutError::CartNotFound)?;

    Order::from_cart(order_id, &cart).map_err(CheckoutError::Domain)
}
