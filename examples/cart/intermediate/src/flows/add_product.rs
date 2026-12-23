// Sketch. API validates the quantity before calling. The flow receives Quantity.

use crate::domain::cart::{Cart, CartError, CartId, ProductId};
use crate::domain::quantity::Quantity;
use crate::fx::db;

#[derive(Debug)]
pub enum AddProductError {
    CartNotFound,
    ProductNotFound,
    Domain(CartError),
    Db(&'static str),
}

pub async fn add_product(
    tx: &mut (),
    cart_id: CartId,
    product_id: ProductId,
    quantity: Quantity,
) -> Result<Cart, AddProductError> {
    let mut cart = db::get_cart(tx, cart_id)
        .await
        .map_err(AddProductError::Db)?
        .ok_or(AddProductError::CartNotFound)?;
    let product = db::get_product(tx, product_id)
        .await
        .map_err(AddProductError::Db)?
        .ok_or(AddProductError::ProductNotFound)?;

    cart.add_product(product.id(), quantity, product.stock)
        .map_err(AddProductError::Domain)?;
    Ok(cart)
}
