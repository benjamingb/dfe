// Sketch. API saves the order, commits, and coordinates follow-up actions.

use crate::api::actions::complete_checkout::{self, CompletionError};
use crate::domain::{CartId, OrderId};
use crate::flows::checkout;
use crate::fx::db;

#[derive(Debug)]
pub enum ApiError {
    Checkout(checkout::CheckoutError),
    Database(&'static str),
    AfterCommit {
        order_id: OrderId,
        cause: CompletionError,
    },
}

pub async fn post_checkout(cart_id: CartId, order_id: OrderId) -> Result<OrderId, ApiError> {
    let mut tx = ();

    let order = checkout::checkout(&mut tx, cart_id, order_id)
        .await
        .map_err(ApiError::Checkout)?;

    db::insert_order(&mut tx, &order)
        .await
        .map_err(ApiError::Database)?;
    // tx.commit(): the driver is omitted; actions run only after a successful commit.

    complete_checkout::run(&order)
        .await
        .map_err(|cause| ApiError::AfterCommit {
            order_id: order.id,
            cause,
        })?;
    Ok(order.id)
}
