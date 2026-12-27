-- create_idempotency_keys: the keys of the routes that say idempotent(). On MySQL, whose TEXT ends at 64 KB, response is a
-- MEDIUMTEXT.
CREATE TABLE idempotency_keys (
    id VARCHAR(64) PRIMARY KEY,
    fingerprint VARCHAR(64) NOT NULL,
    owner VARCHAR(32) NOT NULL,
    response TEXT NOT NULL,
    expires_at BIGINT NOT NULL
);

CREATE INDEX idempotency_keys_expires_at ON idempotency_keys (expires_at);
