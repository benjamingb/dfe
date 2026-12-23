use crate::domain::{
  Cart, CartId, CartItem, Coupon, CustomerId, Order, Product, ProductId,
  Quantity,
};
use sqlx::{Postgres, Transaction};

fn number(value: i64) -> Result<u64, sqlx::Error> {
  u64::try_from(value).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

fn small(value: i64) -> Result<u32, sqlx::Error> {
  u32::try_from(value).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

fn signed(value: u64) -> Result<i64, sqlx::Error> {
  i64::try_from(value).map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

fn quantity(value: i64) -> Result<Quantity, sqlx::Error> {
  Quantity::try_new(small(value)?).map_err(|error| {
    sqlx::Error::Decode(Box::new(std::io::Error::new(
      std::io::ErrorKind::InvalidData,
      format!("{error:?}"),
    )))
  })
}

pub async fn get_product(
  tx: &mut Transaction<'_, Postgres>,
  id: ProductId,
) -> Result<Option<Product>, sqlx::Error> {
  let row = sqlx::query_as::<_, (i64, i64, bool, i64)>(
    "SELECT 
        id, 
        stock, 
        active, 
        unit_price_cents 
        FROM products WHERE id = $1",
  )
  .bind(signed(id.0)?)
  .fetch_optional(&mut **tx)
  .await?;
  row
    .map(|(id, stock, active, price)| {
      Ok(Product {
        id: ProductId(number(id)?),
        stock: small(stock)?,
        active,
        unit_price_cents: number(price)?,
      })
    })
    .transpose()
}

pub async fn get_cart(
  tx: &mut Transaction<'_, Postgres>,
  id: CartId,
) -> Result<Option<Cart>, sqlx::Error> {
  let row = sqlx::query_as::<_, (i64, i64, Option<String>, Option<i32>, Option<bool>)>(
        "SELECT 
            id, 
            customer_id, 
            coupon_code, 
            coupon_percent, 
            coupon_active 
        FROM carts 
        WHERE id = $1"
    ).bind(signed(id.0)?).fetch_optional(&mut **tx).await?;
  let Some((id, customer, code, percent, active)) = row else {
    return Ok(None);
  };
  let items = sqlx::query_as::<_, (i64, i64)>(
    "SELECT 
        product_id, 
        quantity 
      FROM cart_items 
      WHERE cart_id = $1",
  )
  .bind(id)
  .fetch_all(&mut **tx)
  .await?;
  let mut cart = Cart {
    id: CartId(number(id)?),
    customer_id: CustomerId(number(customer)?),
    items: Vec::new(),
    coupon: None,
  };
  for (id, value) in items {
    cart.items.push(CartItem {
      product_id: ProductId(number(id)?),
      quantity: quantity(value)?,
    });
  }
  if let (Some(code), Some(percent), Some(active)) = (code, percent, active) {
    cart.coupon = Some(Coupon {
      code,
      percent: u8::try_from(percent)
        .map_err(|error| sqlx::Error::Decode(Box::new(error)))?,
      active,
    });
  }
  Ok(Some(cart))
}

pub async fn update_cart(
  tx: &mut Transaction<'_, Postgres>,
  cart: &Cart,
) -> Result<(), sqlx::Error> {
  sqlx::query(
    "INSERT INTO carts (id, customer_id, coupon_code, coupon_percent, coupon_active) 
    VALUES ($1,$2,$3,$4,$5) 
    ON CONFLICT (id)
    DO UPDATE SET customer_id=EXCLUDED.customer_id,
                  coupon_code=EXCLUDED.coupon_code,
                  coupon_percent=EXCLUDED.coupon_percent,
                  coupon_active=EXCLUDED.coupon_active"
  )
        .bind(signed(cart.id.0)?).bind(signed(cart.customer_id.0)?)
        .bind(cart.coupon.as_ref().map(|c| c.code.clone()))
        .bind(cart.coupon.as_ref().map(|c| i32::from(c.percent)))
        .bind(cart.coupon.as_ref().map(|c| c.active))
        .execute(&mut **tx).await?;
  sqlx::query("DELETE FROM cart_items WHERE cart_id = $1")
    .bind(signed(cart.id.0)?)
    .execute(&mut **tx)
    .await?;
  for item in &cart.items {
    sqlx::query("INSERT INTO cart_items (cart_id, product_id, quantity) VALUES ($1,$2,$3)")
            .bind(signed(cart.id.0)?)
            .bind(signed(item.product_id.0)?).bind(i64::from(item.quantity.as_inner()))
            .execute(&mut **tx).await?;
  }
  Ok(())
}

pub async fn insert_order(
  tx: &mut Transaction<'_, Postgres>,
  order: &Order,
) -> Result<(), sqlx::Error> {
  sqlx::query(
    "INSERT INTO orders (id, cart_id, total_cents) VALUES ($1,$2,$3)",
  )
  .bind(signed(order.id.0)?)
  .bind(signed(order.cart_id.0)?)
  .bind(signed(order.total_cents)?)
  .execute(&mut **tx)
  .await?;
  Ok(())
}