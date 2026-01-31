# Trunk Blocked - Alternative Setup Complete! 🎉

## Problem
Windows Application Control policy blocked `trunk.exe` from running.

## Solution Implemented
Instead of using Trunk, we're now using the standard `wasm-pack` tool and serving the frontend directly from the backend server on a single port.

## What Changed

### 1. Backend Now Serves Static Files
- Added `tower-http` "fs" feature to [backend/Cargo.toml](backend/Cargo.toml)
- Backend now serves frontend files from `backend/static/` directory
- Frontend is accessible at `http://localhost:3000/` (same port as API)

### 2. Frontend Converted to Library
- Renamed `frontend/src/main.rs` → `frontend/src/lib.rs`
- Added `[lib]` section with `crate-type = ["cdylib", "rlib"]` to [frontend/Cargo.toml](frontend/Cargo.toml)
- Changed entry point from `fn main()` to `#[wasm_bindgen(start)] pub fn run_app()`

### 3. Build Output Location
- Frontend builds to `backend/static/pkg/` instead of separate directory
- Simple HTML file at `backend/static/index.html` loads the WASM

## How to Run

### Option 1: Quick Start (Recommended)
```powershell
# From backend directory
cd backend
cargo run
```

Then open browser to: **http://localhost:3000/**

### Option 2: Development Mode with Auto-Rebuild

**Terminal 1 - Backend:**
```powershell
cd backend
cargo watch -x run
```

**Terminal 2 - Frontend (rebuild on changes):**
```powershell
cd frontend
# After making changes, run:
wasm-pack build --target web --out-dir ../backend/static/pkg
```

## Build Commands

### Build Frontend Only
```powershell
cd frontend
wasm-pack build --target web --out-dir ../backend/static/pkg
```

### Build Backend Only
```powershell
cd backend
cargo build --release
```

### Full Build
```powershell
# Build frontend
cd frontend
wasm-pack build --target web --out-dir ../backend/static/pkg

# Build backend
cd ../backend
cargo build --release

# Run
cargo run --release
```

## Project Structure
```
backend/
  ├── src/           # Backend Rust code
  ├── static/        # Frontend files (served by backend)
  │   ├── index.html
  │   └── pkg/       # WASM output from frontend build
  │       ├── frontend.js
  │       ├── frontend_bg.wasm
  │       └── ...
  └── Cargo.toml

frontend/
  ├── src/
  │   ├── lib.rs     # Entry point (was main.rs)
  │   ├── pages/     # Page components
  │   ├── components/# UI components
  │   └── services/  # API client
  └── Cargo.toml
```

## Advantages of This Approach

1. ✅ **Single Port**: Frontend and backend on same port (no CORS issues)
2. ✅ **Standard Tools**: Uses `wasm-pack` (official Rust WebAssembly tool)
3. ✅ **No External Servers**: Backend serves everything
4. ✅ **Works with Application Control**: No blocked executables
5. ✅ **Production Ready**: Same setup for development and production

## Next Steps

1. **Start the server:**
   ```powershell
   cd backend
   cargo run
   ```

2. **Open browser to:** http://localhost:3000/

3. **Check the pages:**
   - Home: http://localhost:3000/
   - Login: http://localhost:3000/login
   - Register: http://localhost:3000/register
   - Todos: http://localhost:3000/todos

4. **Make changes:** Edit frontend code, rebuild with wasm-pack, refresh browser

## Troubleshooting

### Frontend not loading?
- Make sure `backend/static/pkg/` directory exists and has files
- Check browser console for errors
- Try rebuilding: `cd frontend && wasm-pack build --target web --out-dir ../backend/static/pkg`

### API calls failing?
- Backend should be running on port 3000
- API is at `http://localhost:3000/api/*`
- Test with: `curl http://localhost:3000/api/test`

### Need to reset?
```powershell
# Clean and rebuild everything
cd frontend
rm -r -fo ../backend/static/pkg
wasm-pack build --target web --out-dir ../backend/static/pkg

cd ../backend
cargo clean
cargo run
```

## Performance Notes

- First build is slow (~30 seconds)
- Subsequent builds are faster (~5-10 seconds)
- WASM file is optimized with `wasm-opt`
- Release builds are much smaller than debug

## Alternative: Install Trunk Later

If you can get IT to whitelist `trunk.exe`, you can still use it:
1. Keep current setup as-is
2. Trunk can build to same `backend/static/` directory
3. Both approaches work with the same code
