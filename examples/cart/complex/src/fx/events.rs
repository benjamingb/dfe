use crate::domain::OrderId;

pub async fn publish_order_created(_order_id: OrderId) -> Result<(), &'static str> {
    Err("publish_order_created: event client not implemented in this sketch")
}
