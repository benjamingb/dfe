pub mod domain {
    #[path = "cart.rs"]
    pub mod cart;
    pub use cart::*;
}
pub mod flows {
    #[path = "add_product.rs"]
    pub mod add_product;
}
pub mod fx {
    #[path = "db.rs"]
    pub mod db;
}
pub mod api {
    #[path = "http.rs"]
    pub mod http;
}

#[cfg(test)]
mod tests {
    use super::domain::*;

    #[test]
    fn cart_rejects_zero_without_changing_items() {
        let mut cart = Cart { id: CartId(1), customer_id: CustomerId(2), items: vec![] };
        assert!(matches!(cart.add_product(ProductId(3), 0), Err(CartError::InvalidQuantity)));
        assert!(cart.items.is_empty());
        cart.add_product(ProductId(3), 2).unwrap();
        cart.add_product(ProductId(3), 3).unwrap();
        assert_eq!(cart.items[0].quantity, 5);
    }
}
