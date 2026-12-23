use crate::domain::OrderId;

pub async fn charge(_order_id: OrderId) -> Result<(), &'static str> {
    Err("charge: payment client not implemented in this sketch")
}
