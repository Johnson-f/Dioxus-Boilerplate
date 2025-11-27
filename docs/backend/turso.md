# Turso Setup Guide

This guide will help you set up the Tradistry API with Turso database and Clerk authentication.

## Architecture Overview

This system implements a multi-tenant architecture where:
- **Supabase** handles user authentication and sends webhooks when users sign up
- **Turso** provides individual databases for each user
- A **central registry database** stores mappings between users and their databases
- Each user gets their own isolated database upon signup

## Prerequisites

1. **Turso Account**: Sign up at https://turso.tech
2. **Supabase Account**: Sign up at https://supabase.com
3. **Rust**: Latest stable version

## Step 1: Set Up Turso

### 1.1 Install Turso CLI
```bash
curl -sSfL https://get.tur.so/install.sh | bash
```

### 1.2 Login to Turso
```bash
turso auth login
```

### 1.3 Create Organization (if needed)
```bash
turso org create your-org-name

# This goes into the .env file 
TURSO_ORG=your-org-name
```

### 1.4 Create Central Registry Database
```bash
# Create the main database for storing user database mappings
turso db create registry-db

# Get the database URL and create a token
turso db show registry-db
# This goes into the .env file 
REGISTRY_DB_URL=libsql://registry-db.turso.io

turso db tokens create registry-db
# This goes into the .env file 
REGISTRY_DB_TOKEN=your-registry-db-auth-token
```

### 1.5 Initialize Registry Database Schema
```bash
# Connect to your registry database
turso db shell registry-db
```

### Create a new folder in the backend folder 
backend/database/01_users_table.sql 
## Put this in the code 
```sql
-- Central registry table for storing user database credentials
-- This table stores information about each user's individual Turso database
CREATE TABLE IF NOT EXISTS user_databases (
  user_id TEXT PRIMARY KEY,      -- Clerk user ID (e.g., "user_2Yg1FvXq9g9eQ8xM8Qh9tL2vT3K")
  email TEXT NOT NULL,           -- User's email address from Clerk
  db_name TEXT NOT NULL,         -- Database name (typically matches user_id)
  db_url TEXT NOT NULL,          -- Turso database URL
  db_token TEXT NOT NULL,        -- Turso database access token
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```
```sql  
-- Indexes 
-- Add storage_used_bytes column for tracking user database size (migration for existing databases)
ALTER TABLE user_databases ADD COLUMN IF NOT EXISTS storage_used_bytes INTEGER NOT NULL DEFAULT 0;

-- Index for faster lookups by email
CREATE INDEX IF NOT EXISTS idx_user_databases_email ON user_databases(email);
```

# Then run this 
```bash
.read database/01_users_table.sql
.exit
```

### 1.6 Get API Token
```bash
turso auth api-tokens mint your-token-name

# This goes into the .env file 
TURSO_API_TOKEN=your-turso-api-token
```