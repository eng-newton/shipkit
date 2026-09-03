-- Add migration script here
-- One `users` table holds the shared identity/auth fields for every role.
-- Each role gets its own small "profile" table for role-specific fields.
-- This keeps auth logic in one place while letting each role grow
-- independently (e.g. a landlord has M-Pesa paybill info, a tenant has
-- an emergency contact).
--
-- Note: `id` has no DB-side default — the API generates a v4 UUID in
-- Rust before inserting, so no pgcrypto/uuid-ossp extension is needed.

CREATE TYPE user_role AS ENUM (
  'admin',
  'owner',
  'manager',
  'caretaker',
  'tenant',
  'security'
);

CREATE TABLE users (
    id            UUID PRIMARY KEY,
    full_name     TEXT NOT NULL,
    email         TEXT NOT NULL UNIQUE,
    phone         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role          user_role NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE landlord_profiles (
    user_id        UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    national_id    TEXT,
    business_name  TEXT,
    mpesa_paybill  TEXT,
    mpesa_till     TEXT
);

CREATE TABLE property_manager_profiles (
    user_id      UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    national_id  TEXT,
    -- the landlord this property manager works for (optional at creation time)
    landlord_id  UUID REFERENCES users(id)
);

CREATE TABLE caretaker_profiles (
    user_id               UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    national_id           TEXT,
    -- the property manager this caretaker reports to (optional at creation time)
    property_manager_id   UUID REFERENCES users(id)
);

CREATE TABLE tenant_profiles (
    user_id                    UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    national_id                TEXT,
    emergency_contact_name     TEXT,
    emergency_contact_phone    TEXT
);



