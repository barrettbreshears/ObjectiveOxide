-- PostgreSQL only. Apply after 001-commerce before accepting commerce traffic.
-- Preserve 001's migration history; SQLite INTEGER is already signed 64-bit.
ALTER TABLE products
    ALTER COLUMN price_cents TYPE BIGINT,
    ALTER COLUMN active TYPE BIGINT,
    ALTER COLUMN created_at TYPE BIGINT,
    ALTER COLUMN updated_at TYPE BIGINT;
ALTER TABLE inventory
    ALTER COLUMN available_quantity TYPE BIGINT,
    ALTER COLUMN reserved_quantity TYPE BIGINT,
    ALTER COLUMN updated_at TYPE BIGINT;
ALTER TABLE carts
    ALTER COLUMN created_at TYPE BIGINT,
    ALTER COLUMN updated_at TYPE BIGINT;
ALTER TABLE cart_items
    ALTER COLUMN quantity TYPE BIGINT,
    ALTER COLUMN unit_price_cents TYPE BIGINT;
ALTER TABLE orders
    ALTER COLUMN subtotal_cents TYPE BIGINT,
    ALTER COLUMN total_cents TYPE BIGINT,
    ALTER COLUMN created_at TYPE BIGINT,
    ALTER COLUMN updated_at TYPE BIGINT;
ALTER TABLE order_items
    ALTER COLUMN quantity TYPE BIGINT,
    ALTER COLUMN unit_price_cents TYPE BIGINT;
ALTER TABLE inventory_reservations
    ALTER COLUMN quantity TYPE BIGINT,
    ALTER COLUMN expires_at TYPE BIGINT,
    ALTER COLUMN created_at TYPE BIGINT;
ALTER TABLE payment_events
    ALTER COLUMN received_at TYPE BIGINT;
