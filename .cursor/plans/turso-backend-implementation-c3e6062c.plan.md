<!-- c3e6062c-f7fa-4322-a477-b7a52921c5c6 e4360e5c-d0ad-48c5-b779-f38a4fdb772d -->
# Turso Multi-Tenant Database Implementation

## Architecture Overview

The implementation follows a **database-per-user multi-tenant architecture**:

- **Central Registry Database**: Stores user-to-database mappings (`user_databases` table)
- **Per-User Databases**: Each user gets an isolate

### To-dos

- [ ] Add required dependencies to Cargo.toml (libsql, reqwest, serde, tokio, anyhow, chrono)
- [ ] Implement config.rs with TursoConfig and environment variable loading
- [ ] Implement schema.rs with all table definitions and migration helpers
- [ ] Implement client.rs with TursoClient (create_user_database, schema sync)
- [ ] Implement auth.rs for Supabase JWT validation
- [ ] Implement redis.rs for caching layer
- [ ] Implement mod.rs with AppState and module exports
- [ ] Create user registration/login route that triggers database creation