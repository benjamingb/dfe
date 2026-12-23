use crate::domain::Order;
use crate::fx::{events, notifications, payments};

#[derive(Debug)]
pub enum CompletionError {
    Charge(&'static str),
    Publish(&'static str),
    Notify(&'static str),
    Multiple(Vec<CompletionError>),
}

pub async fn run(order: &Order) -> Result<(), CompletionError> {
    let mut failures = Vec::new();
    if let Err(error) = payments::charge(order.id).await { failures.push(CompletionError::Charge(error)); }
    if let Err(error) = events::publish_order_created(order.id).await { failures.push(CompletionError::Publish(error)); }
    if let Err(error) = notifications::send_order_confirmation(order.id).await { failures.push(CompletionError::Notify(error)); }
    match failures.len() {
        0 => Ok(()),
        1 => Err(failures.pop().unwrap()),
        _ => Err(CompletionError::Multiple(failures)),
    }
}
