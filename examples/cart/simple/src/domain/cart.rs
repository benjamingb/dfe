// Sketch. Illustrates domain/ in the simple cart.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CartId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomerId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartItem {
    pub product_id: ProductId,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cart {
    pub id: CartId,
    pub customer_id: CustomerId,
    pub items: Vec<CartItem>,
}

#[derive(Debug)]
pub enum CartError {
    InvalidQuantity,
}

impl Cart {
    pub fn add_product(&mut self, product_id: ProductId, quantity: u32) -> Result<(), CartError> {
        if quantity == 0 {
            return Err(CartError::InvalidQuantity);
        }

        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.product_id == product_id)
        {
            item.quantity = item
                .quantity
                .checked_add(quantity)
                .ok_or(CartError::InvalidQuantity)?;
            return Ok(());
        }

        self.items.push(CartItem {
            product_id,
            quantity,
        });
        Ok(())
    }
}
