// Sketch without a driver. Unimplemented functions return explicit errors.

use crate::domain::cart::{Cart, CartId, Coupon, ProductId};

pub struct Product {
    pub id: ProductId,
    pub stock: u32,
}

impl Product {
    pub fn id(&self) -> ProductId {
        self.id
    }
}

pub async fn get_cart(_tx: &mut (), _cart_id: CartId) -> Result<Option<Cart>, &'static str> {
    Err("get_cart: database access not implemented in this sketch")
}

pub async fn get_product(
    _tx: &mut (),
    _product_id: ProductId,
) -> Result<Option<Product>, &'static str> {
    Err("get_product: database access not implemented in this sketch")
}

pub async fn find_coupon(_tx: &mut (), _code: &str) -> Result<Option<Coupon>, &'static str> {
    Err("find_coupon: database access not implemented in this sketch")
}

pub async fn update_cart(_tx: &mut (), _cart: &Cart) -> Result<(), &'static str> {
    Err("update_cart: database access not implemented in this sketch")
}
