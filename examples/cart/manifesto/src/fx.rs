use crate::domain::{Cart, CartId, Coupon, CustomerId, Order, Product, ProductId};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEvent {
    pub id: u64,
    pub order_id: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalError(pub &'static str);
impl std::fmt::Display for ExternalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for ExternalError {}
type Result<T> = std::result::Result<T, ExternalError>;

#[derive(Clone, Default)]
pub struct State {
    pub carts: HashMap<CartId, Cart>,
    pub products: HashMap<ProductId, Product>,
    pub coupons: HashMap<String, Coupon>,
    pub orders: HashMap<u64, Order>,
    pub pending: Vec<PendingEvent>,
    pub sent: HashSet<u64>,
    pub cache: HashSet<CartId>,
    pub published: Vec<u64>,
    pub notified: Vec<u64>,
    pub charged: Vec<(u64, String)>,
    pub failures: HashSet<&'static str>,
    pub updated_at: u64,
}
#[derive(Clone, Default)]
pub struct Store(pub Arc<Mutex<State>>);
pub struct Transaction {
    pub store: Store,
    pub state: State,
    pub closed: bool,
}
impl Store {
    pub fn begin(&self) -> Transaction {
        Transaction {
            store: self.clone(),
            state: self.0.lock().unwrap().clone(),
            closed: false,
        }
    }
    pub fn state(&self) -> State {
        self.0.lock().unwrap().clone()
    }
}
impl Transaction {
    pub fn commit(mut self) -> Result<()> {
        if self.closed {
            return Err(ExternalError("transaction closed"));
        }
        if self.state.failures.contains("commit") {
            return Err(ExternalError("commit failed"));
        }
        *self.store.0.lock().unwrap() = self.state.clone();
        self.closed = true;
        Ok(())
    }
}
fn check(state: &State, operation: &'static str) -> Result<()> {
    if state.failures.contains(operation) {
        Err(ExternalError(operation))
    } else {
        Ok(())
    }
}

pub mod db {
    use super::*;
    pub fn get_cart(tx: &Transaction, id: CartId) -> Result<Option<Cart>> {
        check(&tx.state, "get_cart")?;
        Ok(tx.state.carts.get(&id).cloned())
    }
    pub fn get_cart_for_customer(tx: &Transaction, id: CartId, customer: CustomerId) -> Result<Option<Cart>> {
        check(&tx.state, "get_cart")?;
        Ok(tx.state.carts.get(&id).filter(|cart| cart.customer_id == customer).cloned())
    }
    pub fn get_product(tx: &Transaction, id: ProductId) -> Result<Option<Product>> {
        check(&tx.state, "get_product")?;
        Ok(tx.state.products.get(&id).cloned())
    }
    pub fn find_coupon(tx: &Transaction, code: &str) -> Result<Option<Coupon>> {
        check(&tx.state, "find_coupon")?;
        Ok(tx.state.coupons.get(code).cloned())
    }
    pub fn coupons(tx: &Transaction) -> Result<Vec<Coupon>> {
        check(&tx.state, "coupons")?;
        Ok(tx.state.coupons.values().cloned().collect())
    }
    pub fn active_products(tx: &Transaction) -> Result<Vec<Product>> {
        check(&tx.state, "products")?;
        Ok(tx
            .state
            .products
            .values()
            .filter(|p| p.active)
            .cloned()
            .collect())
    }
    pub fn update_cart(tx: &mut Transaction, cart: &Cart) -> Result<()> {
        check(&tx.state, "update_cart")?;
        tx.state.carts.insert(cart.id, cart.clone());
        Ok(())
    }
    pub fn insert_order(tx: &mut Transaction, order: &Order) -> Result<()> {
        check(&tx.state, "insert_order")?;
        tx.state.orders.insert(order.id.0, order.clone());
        Ok(())
    }
    pub fn touch_updated_at(tx: &mut Transaction, value: u64) -> Result<()> {
        check(&tx.state, "updated_at")?;
        tx.state.updated_at = value;
        Ok(())
    }
    pub fn queue_event(tx: &mut Transaction, event: PendingEvent) -> Result<()> {
        check(&tx.state, "queue_event")?;
        tx.state.pending.push(event);
        Ok(())
    }
    pub fn pending(store: &Store) -> Result<Vec<PendingEvent>> {
        let state = store.state();
        check(&state, "pending")?;
        Ok(state
            .pending
            .iter()
            .filter(|e| !state.sent.contains(&e.id))
            .cloned()
            .collect())
    }
    pub fn mark_sent(store: &Store, id: u64) -> Result<()> {
        let mut state = store.0.lock().unwrap();
        check(&state, "mark_sent")?;
        state.sent.insert(id);
        Ok(())
    }
}

pub mod cache {
    use super::*;
    pub fn invalidate_cart(store: &Store, id: CartId) -> Result<()> {
        let mut state = store.0.lock().unwrap();
        check(&state, "cache")?;
        state.cache.remove(&id);
        Ok(())
    }
}
pub mod events {
    use super::*;
    pub fn publish_cart_updated(store: &Store, id: CartId) -> Result<()> {
        let state = store.0.lock().unwrap();
        check(&state, "publish_cart")?;
        let _ = id;
        Ok(())
    }
    pub fn publish_order_created(store: &Store, order: &Order) -> Result<()> {
        let mut state = store.0.lock().unwrap();
        check(&state, "publish_order")?;
        state.published.push(order.id.0);
        Ok(())
    }
    pub fn publish_pending(store: &Store, event: &PendingEvent) -> Result<()> {
        let mut state = store.0.lock().unwrap();
        check(&state, "publish_pending")?;
        state.published.push(event.order_id);
        Ok(())
    }
}
pub mod payments {
    use super::*;
    pub fn charge(store: &Store, order: &Order, key: &str) -> Result<()> {
        let mut state = store.0.lock().unwrap();
        check(&state, "payment")?;
        if !state
            .charged
            .iter()
            .any(|(_, idempotency)| idempotency == key)
        {
            state.charged.push((order.id.0, key.to_owned()));
        }
        Ok(())
    }
}
pub mod notifications {
    use super::*;
    pub fn send_order_email(store: &Store, email: &str, order: &Order) -> Result<()> {
        let mut state = store.0.lock().unwrap();
        check(&state, "notification")?;
        if !email.contains('@') {
            return Err(ExternalError("invalid email"));
        }
        state.notified.push(order.id.0);
        Ok(())
    }
}
