use crate::domain::OrderId;

pub async fn send_order_confirmation(_order_id: OrderId) -> Result<(), &'static str> {
    Err("send_order_confirmation: notification client not implemented in this sketch")
}
