CREATE TABLE smoke_item (
    id INTEGER PRIMARY KEY,
    tenant VARCHAR(40) NOT NULL
);

INSERT INTO smoke_item (id, tenant) VALUES (1, 'tenant_a'), (2, 'tenant_b');
