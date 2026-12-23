// Sketch. The intermediate cart uses Quantity instead of a plain u32.

use crate::domain::quantity::{Quantity, QuantityError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CartId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomerId(pub u64);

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
pub struct Coupon {
    pub code: String,
    pub percent: u8,
    pub active: bool,
}

#[derive(Debug)]
pub enum CartError {
    InvalidQuantity(QuantityError),
    InsufficientStock,
    EmptyCart,
    InactiveCoupon,
    InvalidDiscount,
}

impl Cart {
    pub fn add_product(
        &mut self,
        product_id: ProductId,
        quantity: Quantity,
        available_stock: u32,
    ) -> Result<(), CartError> {
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.product_id == product_id)
        {
            let next = item.quantity.as_inner().checked_add(quantity.as_inner())
                .ok_or(CartError::InvalidQuantity(QuantityError::Invalid))?;
            if next > available_stock {
                return Err(CartError::InsufficientStock);
            }
            item.quantity = Quantity::try_new(next).map_err(CartError::InvalidQuantity)?;
            return Ok(());
        }
        if quantity.as_inner() > available_stock {
            return Err(CartError::InsufficientStock);
        }
        self.items.push(CartItem {
            product_id,
            quantity,
        });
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
