# Full-Stack Rust Todo Application

A modern full-stack web application built with Rust, featuring a RESTful API backend and a WebAssembly frontend.

## 🏗️ Architecture

- **Backend**: Axum web framework with PostgreSQL database
- **Frontend**: Yew framework compiled to WebAssembly
- **Authentication**: JWT-based auth with Argon2 password hashing
- **Database**: PostgreSQL with SQLx for type-safe queries

## 📋 Prerequisites

- Rust 1.84+ (stable)
- PostgreSQL 15+
- Trunk (for frontend development)
- Docker & Docker Compose (optional)

## 🚀 Quick Start

### Local Development (Recommended)

1. **Start PostgreSQL**
   - Ensure PostgreSQL is running on port 5432
   - Or use: `docker compose up postgres -d`

2. **Start Backend**
   ```powershell
   cd backend
   cargo run
   ```
   Backend runs on http://localhost:3000

3. **Start Frontend** (in a new terminal)
   ```powershell
   cd frontend
   trunk serve
   ```
   Frontend runs on http://localhost:8080

### Docker Compose

```powershell
# Start all services
docker compose up --build -d

# Or use the startup script
.\start.ps1

# View logs
docker compose logs -f

# Stop services
docker compose down
```

## 📁 Project Structure

```
.
├── backend/              # Axum API server
│   ├── src/
│   │   ├── main.rs      # Server entry point
│   │   ├── handlers.rs  # Todo endpoints
│   │   ├── auth_handlers.rs
│   │   ├── user_handler.rs
│   │   ├── models.rs    # Data models
│   │   ├── config.rs    # Configuration
│   │   ├── errors.rs    # Error handling
│   │   └── middleware.rs
│   ├── migrations/      # Database migrations
│   ├── sql_scripts/     # SQL utility scripts
│   └── Cargo.toml
│
├── frontend/            # Yew WebAssembly app
│   ├── src/
│   │   ├── lib.rs       # App entry point
│   │   ├── components/  # Reusable components
│   │   ├── pages/       # Page components
│   │   └── services/    # API client
│   ├── styles/          # CSS styles
│   ├── index.html       # HTML template
│   ├── Trunk.toml       # Trunk config
│   └── Cargo.toml
│
├── config/              # Application configuration
│   └── default.toml
├── docker-compose.yml   # Docker services
└── Cargo.toml          # Workspace manifest
```

## 🔑 Default Admin Account

Default admin credentials are created on first run:
- **Username**: `admin`
- **Password**: `admin123`

**⚠️ Change this password immediately in production!**

See [DEFAULT_ADMIN.md](DEFAULT_ADMIN.md) for details.

## 🔗 API Endpoints

### Public Routes
- `POST /api/auth/register` - Register new user
- `POST /api/auth/login` - Login and get JWT token

### Protected Routes (require JWT)
- `GET /api/auth/profile` - Get user profile
- `GET /api/todos` - List all todos
- `POST /api/todos` - Create new todo
- `GET /api/todos/:id` - Get specific todo
- `PATCH /api/todos/:id` - Update todo
- `DELETE /api/todos/:id` - Delete todo

## 🛠️ Development Commands

### Backend
```powershell
cd backend

# Run with auto-reload
cargo watch -x run

# Run tests
cargo test

# Run migrations
sqlx migrate run

# Format code
cargo fmt

# Check for issues
cargo clippy
```

### Frontend
```powershell
cd frontend

# Development server
trunk serve

# Build for production
trunk build --release

# Watch for changes
trunk watch
```

## 🔧 Configuration

Configuration is loaded from `config/default.toml`. Key settings:

- Server host and port
- Database connection
- JWT secret
- CORS settings
- Rate limiting

Environment variables can override config file settings.

## 📝 Database Setup

The backend automatically runs migrations on startup. To manually manage migrations:

```powershell
cd backend

# Create new migration
sqlx migrate add <migration_name>

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

## 🐳 Docker Notes

- Uses multi-stage builds for optimized images
- Postgres data persists in Docker volume
- Health checks ensure services start in correct order
- See [DOCKER.md](DOCKER.md) for detailed Docker documentation

## 📚 Additional Documentation

- [QUICKSTART.md](QUICKSTART.md) - Quick setup guide
- [DEFAULT_ADMIN.md](DEFAULT_ADMIN.md) - Admin account details
- [DOCKER.md](DOCKER.md) - Docker usage guide
- [IMPROVEMENTS.md](IMPROVEMENTS.md) - Planned improvements
- [backend/TEST_README.md](backend/TEST_README.md) - API testing guide

## 🧪 Testing

Test files are available in `backend/`:
- `test_auth.http` - Authentication endpoint tests
- `test_todos.http` - Todo endpoint tests
- `test_full_cycle.http` - Complete workflow tests
- `test_auth.ps1` - PowerShell test script

Use with REST clients like VS Code REST Client extension or curl.

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linters
5. Submit a pull request

## 📄 License

This project is available as open source.

## 🎯 Tech Stack

**Backend:**
- Axum - Web framework
- SQLx - Type-safe SQL
- Tower - Middleware
- Serde - Serialization
- Argon2 - Password hashing
- JWT - Token authentication

**Frontend:**
- Yew - Reactive framework
- Yew Router - Client-side routing
- Gloo - Browser APIs
- wasm-bindgen - JavaScript interop
- Web-sys - Web APIs

**DevOps:**
- Docker - Containerization
- Docker Compose - Service orchestration
- PostgreSQL - Database
