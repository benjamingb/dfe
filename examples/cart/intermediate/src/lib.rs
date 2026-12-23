pub mod domain {
    #[path = "cart.rs"]
    pub mod cart;
    #[path = "quantity.rs"]
    pub mod quantity;
}
pub mod flows {
    #[path = "add_product.rs"]
    pub mod add_product;
    #[path = "apply_coupon.rs"]
    pub mod apply_coupon;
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
    use super::domain::{cart::*, quantity::*};

    #[test]
    fn stock_and_quantity_are_domain_rules() {
        let mut cart = Cart { id: CartId(1), customer_id: CustomerId(2), items: vec![], coupon: None };
        assert!(matches!(cart.add_product(ProductId(3), Quantity::try_new(3).unwrap(), 2), Err(CartError::InsufficientStock)));
        cart.add_product(ProductId(3), Quantity::try_new(98).unwrap(), 100).unwrap();
        assert!(matches!(cart.add_product(ProductId(3), Quantity::try_new(2).unwrap(), 100), Err(CartError::InvalidQuantity(QuantityError::Invalid))));
        assert_eq!(cart.items[0].quantity.as_inner(), 98);
        assert!(matches!(cart.add_product(ProductId(3), Quantity::try_new(2).unwrap(), 99), Err(CartError::InsufficientStock)));
    }
}
