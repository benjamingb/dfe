CREATE TABLE products (
    id bigint PRIMARY KEY, stock bigint NOT NULL, active boolean NOT NULL, unit_price_cents bigint NOT NULL
);
CREATE TABLE carts (
    id bigint PRIMARY KEY, customer_id bigint NOT NULL, coupon_code text, coupon_percent integer, coupon_active boolean
);
CREATE TABLE cart_items (
    cart_id bigint REFERENCES carts(id), product_id bigint REFERENCES products(id), quantity bigint NOT NULL,
    PRIMARY KEY (cart_id, product_id)
);
CREATE TABLE orders (
    id bigint PRIMARY KEY, cart_id bigint REFERENCES carts(id), total_cents bigint NOT NULL
);
