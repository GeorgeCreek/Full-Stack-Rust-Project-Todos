# Docker Setup - Currently In Progress

## Current Status
⚠️ Docker build is experiencing issues with Rust edition2024 dependencies.

## Issue
Some Rust dependencies (`time-core`, `home`) require edition2024, which isn't stable yet in Rust 1.84.

## Temporary Solution
Run the app locally without Docker:

**Terminal 1 - Backend:**
```powershell
cd backend
cargo run
```

**Terminal 2 - Frontend:**
```powershell
cd frontend
trunk serve
```

**PostgreSQL:**
Use your existing local PostgreSQL instance.

## Future Fix Options
1. Wait for Rust 1.88+ to be stable
2. Use nightly Rust in Docker
3. Lock all dependencies to pre-edition2024 versions

## Files Ready
- ✅ `docker-compose.yml` - Configuration complete
- ✅ `backend/Dockerfile` - Needs Rust nightly or 1.88+
- ✅ `frontend/Dockerfile` - Needs Rust nightly or 1.88+
- ✅ Database migrations auto-run in backend
- ✅ `.dockerignore` files configured

Once Rust 1.88 is stable or we switch to nightly, just run:
```powershell
docker-compose up --build -d
```
