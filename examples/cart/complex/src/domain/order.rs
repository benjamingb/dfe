// Sketch. The order is the business result of checkout.

#[derive(Debug, Clone, Copy)]
pub struct OrderId(pub u64);

#[derive(Debug, Clone, Copy)]
pub struct CartId(pub u64);

#[derive(Debug)]
pub struct CartItem {
    pub quantity: u32,
    pub unit_price_cents: u64,
}

#[derive(Debug)]
pub struct Cart {
    pub id: CartId,
    pub items: Vec<CartItem>,
    pub discount_percent: u8,
}

#[derive(Debug)]
pub struct Order {
    pub id: OrderId,
    pub cart_id: CartId,
    pub total_cents: u64,
}

#[derive(Debug)]
pub enum OrderError {
    EmptyCart,
    InvalidQuantity,
    InvalidDiscount,
    TotalOverflow,
}

impl Order {
    pub fn from_cart(id: OrderId, cart: &Cart) -> Result<Self, OrderError> {
        if cart.items.is_empty() {
            return Err(OrderError::EmptyCart);
        }
        if cart.discount_percent > 100 {
            return Err(OrderError::InvalidDiscount);
        }

        let mut subtotal = 0_u64;
        for item in &cart.items {
            if item.quantity == 0 || item.quantity > 99 {
                return Err(OrderError::InvalidQuantity);
            }
            let line_total = item
                .unit_price_cents
                .checked_mul(u64::from(item.quantity))
                .ok_or(OrderError::TotalOverflow)?;
            subtotal = subtotal
                .checked_add(line_total)
                .ok_or(OrderError::TotalOverflow)?;
        }

        // Round the discount down to cents.
        let discount = u128::from(subtotal) * u128::from(cart.discount_percent) / 100;
        let total_cents = u64::try_from(u128::from(subtotal) - discount)
            .map_err(|_| OrderError::TotalOverflow)?;
        Ok(Self {
            id,
            cart_id: cart.id,
            total_cents,
        })
    }
}
