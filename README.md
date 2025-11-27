# Development

A fullstack Dioxus application with authentication, user database management, and multi-platform support.

## Project Structure

```
# You can name your project anything you want, but it's best to keep it short and descriptive.
Your-project-name/
├─ README.md
├─ Cargo.toml
├─ start.sh              # Script to start the backend server
└─ packages/
   ├─ web/               # Web platform (WASM)
   ├─ desktop/           # Desktop platform
   ├─ mobile/            # Mobile platform
   ├─ api/               # Shared server functions (Dioxus fullstack)
   ├─ backend/           # Backend API server (Actix Web + Turso)
   └─ ui/                 # Shared UI components and client logic
```

## Platform Crates

Each platform crate contains the entry point and platform-specific views. The web platform includes authentication views:

### Web Platform
```
web/
├─ assets/              # Web-specific assets (CSS, favicon)
├─ src/
│  ├─ main.rs          # Entry point and route definitions
│  └─ views/
│     ├─ mod.rs        # Route module exports
│     ├─ home.rs       # Home page (/)
│     ├─ blog.rs       # Blog post page (/blog/:id)
│     ├─ login.rs      # Login page (/login)
│     └─ signup.rs     # Signup page (/signup)
└─ Cargo.toml
```

### Desktop & Mobile Platforms
Similar structure to web, but without authentication views (can be added as needed).

## Shared UI Crate

The `ui` crate contains shared components and client-side logic used across all platforms. It includes authentication components and context:

```
ui/
├─ assets/             # Shared assets
├─ src/
│  ├─ lib.rs          # Entry point, exports all modules
│  ├─ auth/           # Authentication module
│  │  ├─ mod.rs       # Auth module exports
│  │  ├─ context.rs   # AuthContext provider and use_auth hook
│  │  ├─ client.rs    # SupabaseClient - calls server functions
│  │  ├─ login_form.rs # Login form component
│  │  ├─ signup_form.rs # Signup form component
│  │  └─ types.rs     # Auth types (AuthError, AuthResponse, etc.)
│  ├─ navbar.rs       # Navigation bar component
│  ├─ hero.rs         # Hero section component
│  └─ echo.rs         # Echo component (example server function usage)
└─ Cargo.toml
```

**Key Features:**
- **Authentication**: Complete auth system with login/signup forms
- **Context API**: `AuthProvider` and `use_auth()` hook for managing auth state
- **Server Functions**: Client calls Dioxus server functions (not direct HTTP)
- **LocalStorage**: Token and user data persistence

## API Crate (Server Functions)

The `api` crate contains Dioxus server functions that run on the server and can be called from the client like regular async functions. These functions handle authentication and communicate with the backend API.

```
api/
├─ src/
│  ├─ lib.rs          # Main exports and shared types
│  │                  # - echo() - Example server function
│  │                  # - initialize_user_database() - Initialize user's Turso DB
│  │                  # - get_user_info() - Get user database info
│  └─ auth/           # Authentication server functions
│     ├─ mod.rs       # Auth module exports
│     ├─ login.rs     # POST /api/auth/login - Sign in user
│     ├─ sign_up.rs   # POST /api/auth/signup - Sign up new user
│     └─ types.rs     # Auth types (AuthResponse, SupabaseUser)
└─ Cargo.toml
```

**Server Functions:**
- `api::auth::login(email, password)` - Authenticate user with Supabase
- `api::auth::signup(email, password)` - Create new user account
- `api::initialize_user_database(token)` - Initialize user's Turso database
- `api::get_user_info(token)` - Get user's database information

**Note:** Server functions are automatically available on both server and client. On the client (WASM), they make HTTP requests. On the server, they execute directly.

## Backend Crate

The `backend` crate is a standalone Actix Web server that handles:
- User database initialization (Turso)
- JWT authentication (Supabase)
- Database management operations

```
backend/
├─ src/
│  ├─ main.rs         # Actix Web server setup and routes
│  ├─ routes/
│  │  ├─ mod.rs       # Route module exports
│  │  └─ users.rs      # User routes (/api/users/initialize, /api/users/info)
│  └─ Turso/          # Turso database client
│     ├─ mod.rs        # Turso module exports
│     ├─ config.rs     # Configuration (env vars, Supabase config)
│     ├─ client.rs     # TursoClient - database creation/management
│     ├─ schema.rs     # Database schema initialization
│     └─ auth.rs       # JWT validation and Supabase claims
├─ ENV_SETUP.md       # Environment variable setup guide
└─ Cargo.toml
```

**Key Features:**
- **Turso Integration**: Creates and manages user databases in Turso
- **Supabase Auth**: Validates JWT tokens from Supabase
- **Database Groups**: Uses "users-data" group in Turso for user databases
- **Registry Database**: Central registry to track user databases

## Getting Started

### 1. Start the Backend

```bash
./start.sh
```

This starts the Actix Web backend server on port 9000 (default).

### 2. Start the Frontend

Navigate to the web platform:
```bash
cd packages/web
```

Serve the Dioxus app:
```bash
dx serve
```

The app will be available at `http://localhost:8080` (default).

### 3. Environment Variables

See `packages/backend/ENV_SETUP.md` for required environment variables:
- Supabase configuration (URL, keys)
- Turso configuration (API token, org, registry DB)
- Backend URL

## Authentication Flow

1. **User signs up/logs in** → `ui/src/auth/` components
2. **Client calls server function** → `api/src/auth/` server functions
3. **Server function calls Supabase** → Authenticates user
4. **On successful login** → `api::initialize_user_database()` is called
5. **Backend creates Turso database** → User gets their own database
6. **Tokens stored in LocalStorage** → User stays logged in

