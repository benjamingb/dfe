// Sketch. GET does not go through a flow. Applying a coupon does.

use crate::domain::cart::{Cart, CartId, ProductId};
use crate::domain::quantity::{Quantity, QuantityError};
use crate::flows::{add_product, apply_coupon};
use crate::fx::db;

#[derive(Debug)]
pub enum ApiError {
    InvalidQuantity(QuantityError),
    AddProduct(add_product::AddProductError),
    ApplyCoupon(apply_coupon::ApplyCouponError),
    Database(&'static str),
}

pub async fn get_cart(cart_id: CartId) -> Result<Option<Cart>, ApiError> {
    let mut connection = ();
    db::get_cart(&mut connection, cart_id)
        .await
        .map_err(ApiError::Database)
}

pub async fn post_cart_item(
    cart_id: CartId,
    product_id: ProductId,
    quantity: u32,
) -> Result<Cart, ApiError> {
    let quantity = Quantity::try_new(quantity).map_err(ApiError::InvalidQuantity)?;
    let mut tx = ();
    let cart = add_product::add_product(&mut tx, cart_id, product_id, quantity)
        .await
        .map_err(ApiError::AddProduct)?;
    db::update_cart(&mut tx, &cart)
        .await
        .map_err(ApiError::Database)?;
    // tx.commit(): the driver and real transaction are omitted in this sketch.
    Ok(cart)
}

pub async fn post_coupon(cart_id: CartId, code: String) -> Result<Cart, ApiError> {
    let mut tx = ();
    let cart = apply_coupon::apply_coupon(&mut tx, cart_id, &code)
        .await
        .map_err(ApiError::ApplyCoupon)?;
    db::update_cart(&mut tx, &cart)
        .await
        .map_err(ApiError::Database)?;
    // tx.commit()
    Ok(cart)
}
