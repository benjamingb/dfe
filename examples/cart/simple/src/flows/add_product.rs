// Sketch. Reads, applies rules, and returns the cart without persisting it.

use crate::domain::{Cart, CartId, ProductId};
use crate::fx::db;

#[derive(Debug)]
pub enum AddProductError {
    CartNotFound,
    ProductNotFound,
    InsufficientStock,
    InvalidQuantity,
    Db(&'static str),
}

pub async fn add_product(
    tx: &mut (),
    cart_id: CartId,
    product_id: ProductId,
    quantity: u32,
) -> Result<Cart, AddProductError> {
    let mut cart = db::get_cart(tx, cart_id)
        .await
        .map_err(AddProductError::Db)?
        .ok_or(AddProductError::CartNotFound)?;

    let product = db::get_product(tx, product_id)
        .await
        .map_err(AddProductError::Db)?
        .ok_or(AddProductError::ProductNotFound)?;

    let existing = cart
        .items
        .iter()
        .find(|item| item.product_id == product_id)
        .map_or(0, |item| item.quantity);
    let total = existing
        .checked_add(quantity)
        .ok_or(AddProductError::InvalidQuantity)?;
    if product.stock < total {
        return Err(AddProductError::InsufficientStock);
    }

    cart.add_product(product.id, quantity)
        .map_err(|_| AddProductError::InvalidQuantity)?;

    Ok(cart)
}
