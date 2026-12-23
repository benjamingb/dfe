// Sketch. API uses this function to save the order returned by the flow.

use crate::domain::{Cart, CartId, Order};

pub async fn get_cart(_tx: &mut (), _cart_id: CartId) -> Result<Option<Cart>, &'static str> {
    Err("get_cart: database access not implemented in this sketch")
}

pub async fn insert_order(_tx: &mut (), _order: &Order) -> Result<(), &'static str> {
    Err("insert_order: database access not implemented in this sketch")
}
