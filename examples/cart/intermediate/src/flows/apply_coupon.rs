// Sketch. The flow queries the coupon; the domain decides whether it can be applied.

use crate::domain::cart::{Cart, CartError, CartId};
use crate::fx::db;

#[derive(Debug)]
pub enum ApplyCouponError {
    CartNotFound,
    UnknownCoupon,
    Domain(CartError),
    Db(&'static str),
}

pub async fn apply_coupon(
    tx: &mut (),
    cart_id: CartId,
    code: &str,
) -> Result<Cart, ApplyCouponError> {
    if code.trim().is_empty() {
        return Err(ApplyCouponError::UnknownCoupon);
    }

    let mut cart = db::get_cart(tx, cart_id)
        .await
        .map_err(ApplyCouponError::Db)?
        .ok_or(ApplyCouponError::CartNotFound)?;
    let coupon = db::find_coupon(tx, code)
        .await
        .map_err(ApplyCouponError::Db)?
        .ok_or(ApplyCouponError::UnknownCoupon)?;

    cart.apply_coupon(coupon)
        .map_err(ApplyCouponError::Domain)?;
    Ok(cart)
}
