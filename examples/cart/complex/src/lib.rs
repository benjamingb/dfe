pub mod domain {
    #[path = "order.rs"]
    pub mod order;
    pub use order::*;
}
pub mod flows {
    #[path = "checkout.rs"]
    pub mod checkout;
}
pub mod fx {
    #[path = "db.rs"]
    pub mod db;
    #[path = "events.rs"]
    pub mod events;
    #[path = "notifications.rs"]
    pub mod notifications;
    #[path = "payments.rs"]
    pub mod payments;
}
pub mod api {
    #[path = "http.rs"]
    pub mod http;
    pub mod actions {
        #[path = "complete_checkout.rs"]
        pub mod complete_checkout;
    }
}

#[cfg(test)]
mod tests {
    use super::domain::*;

    #[test]
    fn checkout_calculates_total_and_rounds_discount_down() {
        let cart = Cart { id: CartId(1), items: vec![CartItem { quantity: 3, unit_price_cents: 101 }], discount_percent: 10 };
        let order = Order::from_cart(OrderId(2), &cart).unwrap();
        assert_eq!(order.total_cents, 273);
    }

    #[tokio::test]
    async fn checkout_reports_all_external_failures() {
        let order = Order { id: OrderId(2), cart_id: CartId(1), total_cents: 273 };
        let error = super::api::actions::complete_checkout::run(&order).await.unwrap_err();
        assert!(matches!(error, super::api::actions::complete_checkout::CompletionError::Multiple(failures) if failures.len() == 3));
    }
}
