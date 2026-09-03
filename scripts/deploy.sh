# chmod +x scripts/deploy.sh scripts/migrate.sh

#!/usr/bin/env bash

# ==========================================

# BACKEND V1 — DATABASE MIGRATION SCRIPT

# ==========================================

set -e

echo "=========================================="
echo "Starting database migrations..."
echo "=========================================="

# Move to the project root directory

cd "$(dirname "$0")/.."

# Load environment variables if .env exists

if [ -f ".env" ]; then
echo "Loading environment variables..."
set -a
source .env
set +a
fi

# Ensure DATABASE_URL exists

if [ -z "${DATABASE_URL:-}" ]; then
echo "ERROR: DATABASE_URL is not set."
exit 1
fi

# Check whether sqlx-cli is installed

if ! command -v sqlx >/dev/null 2>&1; then
echo "sqlx-cli is not installed."
echo "Install it using:"
echo "cargo install sqlx-cli --no-default-features --features postgres,rustls"
exit 1
fi

echo "Running SQLx migrations..."

sqlx migrate run

echo "=========================================="
echo "Database migrations completed successfully."
echo "=========================================="
 