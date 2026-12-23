// Sketch. API calls the flow and saves its result in the same transaction.

use crate::domain::{CartId, ProductId};
use crate::flows::add_product;
use crate::fx::db;

pub struct AddProductRequest {
    pub cart_id: CartId,
    pub product_id: ProductId,
    pub quantity: u32,
}

#[derive(Debug)]
pub enum ApiError {
    AddProduct(add_product::AddProductError),
    Database(&'static str),
}

pub async fn post_cart_item(request: AddProductRequest) -> Result<(), ApiError> {
    let mut tx = ();

    let cart = add_product::add_product(
        &mut tx,
        request.cart_id,
        request.product_id,
        request.quantity,
    )
    .await
    .map_err(ApiError::AddProduct)?;

    db::update_cart(&mut tx, &cart)
        .await
        .map_err(ApiError::Database)?;

    // tx.commit()
    Ok(())
}
