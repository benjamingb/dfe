// Sketch. fx/db primitives. SELECT and UPDATE would go here.

use crate::domain::{Cart, CartId, ProductId};

pub struct Product {
    pub id: ProductId,
    pub stock: u32,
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

pub async fn update_cart(_tx: &mut (), _cart: &Cart) -> Result<(), &'static str> {
    Err("update_cart: database access not implemented in this sketch")
}
