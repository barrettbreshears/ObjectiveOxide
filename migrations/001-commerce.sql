CREATE TABLE products (
    id TEXT PRIMARY KEY,
    sku TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
    currency TEXT NOT NULL CHECK (length(currency) = 3),
    active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE inventory (
    product_id TEXT PRIMARY KEY REFERENCES products(id),
    available_quantity INTEGER NOT NULL CHECK (available_quantity >= 0),
    reserved_quantity INTEGER NOT NULL DEFAULT 0 CHECK (reserved_quantity >= 0),
    updated_at INTEGER NOT NULL,
    CHECK (reserved_quantity <= available_quantity)
);

CREATE TABLE carts (
    id TEXT PRIMARY KEY,
    customer_id TEXT,
    status TEXT NOT NULL CHECK (status IN ('active', 'checked_out', 'abandoned')),
    currency TEXT NOT NULL CHECK (length(currency) = 3),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE cart_items (
    cart_id TEXT NOT NULL REFERENCES carts(id) ON DELETE CASCADE,
    product_id TEXT NOT NULL REFERENCES products(id),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price_cents INTEGER NOT NULL CHECK (unit_price_cents >= 0),
    PRIMARY KEY (cart_id, product_id)
);

CREATE TABLE orders (
    id TEXT PRIMARY KEY,
    customer_id TEXT,
    cart_id TEXT UNIQUE REFERENCES carts(id),
    status TEXT NOT NULL CHECK (status IN ('draft', 'awaiting_payment', 'paid', 'fulfillment_pending', 'fulfilled', 'canceled', 'refunded')),
    currency TEXT NOT NULL CHECK (length(currency) = 3),
    subtotal_cents INTEGER NOT NULL CHECK (subtotal_cents >= 0),
    total_cents INTEGER NOT NULL CHECK (total_cents >= 0),
    payment_provider TEXT,
    provider_checkout_id TEXT UNIQUE,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE order_items (
    order_id TEXT NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id TEXT NOT NULL REFERENCES products(id),
    sku TEXT NOT NULL,
    name TEXT NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price_cents INTEGER NOT NULL CHECK (unit_price_cents >= 0),
    PRIMARY KEY (order_id, product_id)
);

CREATE TABLE inventory_reservations (
    id TEXT PRIMARY KEY,
    order_id TEXT NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id TEXT NOT NULL REFERENCES products(id),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    status TEXT NOT NULL CHECK (status IN ('active', 'released', 'consumed')),
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE (order_id, product_id)
);

CREATE TABLE payment_events (
    provider TEXT NOT NULL,
    event_id TEXT NOT NULL,
    order_id TEXT REFERENCES orders(id),
    event_type TEXT NOT NULL,
    received_at INTEGER NOT NULL,
    payload_json TEXT NOT NULL,
    PRIMARY KEY (provider, event_id)
);

CREATE INDEX orders_customer_created ON orders(customer_id, created_at);
CREATE INDEX reservations_active_expiry ON inventory_reservations(status, expires_at);
