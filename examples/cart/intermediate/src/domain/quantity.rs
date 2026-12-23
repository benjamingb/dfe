// Sketch. Quantity validates its range at construction and keeps its field private.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity(u32);

#[derive(Debug)]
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
