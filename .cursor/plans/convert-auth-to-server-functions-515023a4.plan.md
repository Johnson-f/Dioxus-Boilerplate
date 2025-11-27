<!-- 515023a4-e911-4291-9911-c0862b5b1450 03dde491-fd62-410f-b8f9-dec6fefd4e29 -->
# Convert Authentication to Server Functions

## Overview

The current authentication implementation in `packages/ui/src/auth/client.rs` makes direct HTTP requests using `reqwest`, which doesn't work in WebAssembly. We need to convert these to Dioxus server functions that run on the server and can be called from the client.

## Implementation Steps

### 1. Create Server Functions in API Crate

**File: `packages/api/src/auth/mod.rs`**

- Create module file to export auth server functions
- Export `login` and `signup` functions

**File: `packages/api/src/auth/login.rs`**

- Create `#[post("/api/auth/login")]` server function
- Accept `email: String` and `password: String` parameters
- Read `SUPABASE_URL` and `SUPABASE_ANON_KEY` from environment variables
- Make HTTP POST request to Supabase `/auth/v1/token?grant_type=password`
- Return `Result<AuthResponse, ServerFnError>`
- Handle error cases (400, 401) and convert to appropriate `ServerFnError` messages

**File: `packages/api/src/auth/sign_up.rs`**

- Create `#[post("/api/auth/signup")]` server function
- Accept `email: String` and `password: String` parameters
- Read `SUPABASE_URL` and `SUPABASE_ANON_KEY` from environment variables
- Make HTTP POST request to Supabase `/auth/v1/signup`
- Return `Result<AuthResponse, ServerFnError>`
- Handle email confirmation case (when tokens are not present)
- Handle user already exists errors

**File: `packages/api/src/auth/client.rs`**

- This file can remain empty or be removed (not needed for server functions)

### 2. Update API Module Exports

**File: `packages/api/src/lib.rs`**

- Add `pub mod auth;` to export the auth module
- This allows server functions to be accessible as `api::auth::login()` and `api::auth::signup()`

### 3. Update UI Client to Use Server Functions

**File: `packages/ui/src/auth/client.rs`**

- Remove `reqwest` HTTP request code from `login()` and `signup()` methods
- Replace with calls to `api::auth::login(email, password).await` and `api::auth::signup(email, password).await`
- Convert `ServerFnError` to `AuthError` for compatibility with existing code
- Keep localStorage operations (get_token, get_user, is_authenticated, store_auth, logout) as they are client-side only
- Remove `reqwest::Client` usage and related imports

### 4. Update Dependencies

**File: `packages/api/Cargo.toml`**

- Ensure `reqwest` and `serde_json` are available (already present)
- Ensure `dotenvy` is available for environment variables (already present)

**File: `packages/ui/Cargo.toml`**

- Remove `reqwest` dependency from UI crate (no longer needed)
- Keep `gloo-storage` for localStorage operations
- Keep `api` dependency to call server functions

### 5. Type Compatibility

The `AuthResponse` and related types in `packages/ui/src/auth/types.rs` need to be accessible to the server functions. Since they're already in the UI crate and the API crate depends on types that can be serialized, we'll need to either:

- Import the types in the server functions (if they're in a shared location)
- Or ensure the types are properly serializable and can be returned from server functions

Note: Server functions return `ServerFnError` instead of `AuthError`, so the client code will need to convert between them.

## Key Changes Summary

1. **Server Functions**: Create `login` and `signup` server functions in `packages/api/src/auth/`
2. **Client Updates**: Update `SupabaseClient` methods to call server functions instead of making HTTP requests
3. **Error Handling**: Convert `ServerFnError` to `AuthError` in the client code
4. **Environment Variables**: Server functions read Supabase config from environment variables
5. **Dependencies**: Remove `reqwest` from UI crate, keep it in API crate