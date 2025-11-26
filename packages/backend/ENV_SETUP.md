# Environment Variables Setup Guide

Create a `.env` file in the `packages/backend/` directory with the following variables:

## Required Environment Variables

### Turso Database Configuration

```bash
# Central registry database (stores user-to-database mappings)
# Get this from your Turso dashboard - create a database for the registry
REGISTRY_DB_URL=libsql://your-registry-db.turso.io
REGISTRY_DB_TOKEN=your-registry-db-auth-token

# Turso Platform API (for creating new user databases)
# Get your API token from: https://turso.tech/settings/tokens
TURSO_API_TOKEN=your-turso-api-token
# Your Turso organization name (found in your Turso dashboard)
TURSO_ORG=your-turso-organization-name
```

### Supabase Authentication

```bash
# Your Supabase project URL
SUPABASE_URL=https://your-project.supabase.co

# Supabase API keys (found in Project Settings > API)
SUPABASE_ANON_KEY=your-supabase-anon-key
SUPABASE_SERVICE_ROLE_KEY=your-supabase-service-role-key
```

## How to Get These Values

### Turso Setup

1. **Create Registry Database:**
   - Go to [Turso Dashboard](https://turso.tech/)
   - Create a new database (e.g., `cron-job-registry`)
   - Copy the database URL and auth token

2. **Get API Token:**
   - Go to [Turso Settings > Tokens](https://turso.tech/settings/tokens)
   - Create a new token with database creation permissions
   - Copy the token

3. **Get Organization Name:**
   - Your organization name is shown in the Turso dashboard
   - Usually your username or organization slug

### Supabase Setup

1. **Create Supabase Project:**
   - Go to [Supabase Dashboard](https://supabase.com/dashboard)
   - Create a new project or use an existing one

2. **Get API Keys:**
   - Go to Project Settings > API
   - Copy:
     - Project URL → `SUPABASE_URL`
     - `anon` `public` key → `SUPABASE_ANON_KEY`
     - `service_role` `secret` key → `SUPABASE_SERVICE_ROLE_KEY`

## Example .env File

```bash
# Turso
REGISTRY_DB_URL=libsql://cron-registry-abc123.turso.io
REGISTRY_DB_TOKEN=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...
TURSO_API_TOKEN=turso_abc123def456...
TURSO_ORG=my-org

# Supabase
SUPABASE_URL=https://abcdefghijklmnop.supabase.co
SUPABASE_ANON_KEY=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...
SUPABASE_SERVICE_ROLE_KEY=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...
```

## Loading Environment Variables

The application uses `std::env::var()` to load these variables. Make sure to:

1. Create the `.env` file in `packages/backend/`
2. Load it before running the application (using `dotenv` crate or similar)
3. Or export them in your shell before running

### Using dotenv (Recommended)

Add to `Cargo.toml`:
```toml
[dependencies]
dotenv = "0.15"
```

Then in `main.rs`:
```rust
fn main() {
    dotenv::dotenv().ok();
    // ... rest of your code
}
```

