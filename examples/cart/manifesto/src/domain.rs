#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProductId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CustomerId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity(u32);
#[derive(Debug, PartialEq, Eq)]
pub enum QuantityError {
    Invalid,
}
impl Quantity {
    pub fn try_new(raw: u32) -> Result<Self, QuantityError> {
        if raw == 0 || raw > 99 {
            return Err(QuantityError::Invalid);
        }
        Ok(Self(raw))
    }
    pub fn as_inner(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartItem {
    pub product_id: ProductId,
    pub quantity: Quantity,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cart {
    pub id: CartId,
    pub customer_id: CustomerId,
    pub items: Vec<CartItem>,
    pub coupon: Option<Coupon>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub id: ProductId,
    pub stock: u32,
    pub active: bool,
    pub unit_price_cents: u64,
}
impl Product {
    pub fn id(&self) -> ProductId {
        self.id
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coupon {
    pub code: String,
    pub percent: u8,
    pub active: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub cart_id: CartId,
    pub total_cents: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum CartError {
    InvalidQuantity,
    InsufficientStock,
    EmptyCart,
    InactiveCoupon,
    InvalidDiscount,
}
#[derive(Debug, PartialEq, Eq)]
pub enum OrderError {
    EmptyCart,
    InvalidQuantity,
    InvalidDiscount,
    TotalOverflow,
}

impl Cart {
    pub fn add_product(
        &mut self,
        product_id: ProductId,
        quantity: Quantity,
        available_stock: u32,
    ) -> Result<(), CartError> {
        let existing = self
            .items
            .iter()
            .find(|item| item.product_id == product_id)
            .map_or(0, |item| item.quantity.as_inner());
        let next = existing
            .checked_add(quantity.as_inner())
            .ok_or(CartError::InvalidQuantity)?;
        if next > available_stock {
            return Err(CartError::InsufficientStock);
        }
        let next = Quantity::try_new(next).map_err(|_| CartError::InvalidQuantity)?;
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.product_id == product_id)
        {
            item.quantity = next;
        } else {
            self.items.push(CartItem {
                product_id,
                quantity: next,
            });
        }
        Ok(())
    }

    pub fn apply_coupon(&mut self, coupon: Coupon) -> Result<(), CartError> {
        if self.items.is_empty() {
            return Err(CartError::EmptyCart);
        }
        if !coupon.active {
            return Err(CartError::InactiveCoupon);
        }
        if coupon.percent == 0 || coupon.percent > 100 {
            return Err(CartError::InvalidDiscount);
        }
        self.coupon = Some(coupon);
        Ok(())
    }
}

impl Order {
    pub fn from_cart(
        id: OrderId,
        cart: &Cart,
        products: &[(ProductId, u64)],
    ) -> Result<Self, OrderError> {
        if cart.items.is_empty() {
            return Err(OrderError::EmptyCart);
        }
        if cart
            .coupon
            .as_ref()
            .is_some_and(|coupon| !coupon.active || coupon.percent == 0 || coupon.percent > 100)
        {
            return Err(OrderError::InvalidDiscount);
        }
        let mut subtotal = 0u64;
        for item in &cart.items {
            let price = products
                .iter()
                .find(|(id, _)| *id == item.product_id)
                .ok_or(OrderError::InvalidQuantity)?
                .1;
            let line = price
                .checked_mul(u64::from(item.quantity.as_inner()))
                .ok_or(OrderError::TotalOverflow)?;
            subtotal = subtotal
                .checked_add(line)
                .ok_or(OrderError::TotalOverflow)?;
        }
        let discount = cart.coupon.as_ref().map_or(0, |coupon| coupon.percent);
        let amount = u128::from(subtotal) * u128::from(discount) / 100;
        let total =
            u64::try_from(u128::from(subtotal) - amount).map_err(|_| OrderError::TotalOverflow)?;
        Ok(Self {
            id,
            cart_id: cart.id,
            total_cents: total,
        })
    }
}
