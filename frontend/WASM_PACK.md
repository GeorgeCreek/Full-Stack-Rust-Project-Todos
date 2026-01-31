# Building Frontend with wasm-pack

## Install wasm-pack
```powershell
cargo install wasm-pack
```

## Build the frontend
```powershell
cd frontend
wasm-pack build --target web --out-dir pkg
```

## Serve the application

### Option 1: Using Python (if installed)
```powershell
cd frontend
python -m http.server 8081
```

### Option 2: Using basic-http-server (Rust-based)
```powershell
# Install once
cargo install basic-http-server

# Run server
cd frontend
basic-http-server -a 127.0.0.1:8081 .
```

### Option 3: Using miniserve (Rust-based, recommended)
```powershell
# Install once
cargo install miniserve

# Run server
cd frontend
miniserve . -p 8081 --index index.html
```

## Access the app
Open browser to: http://127.0.0.1:8081

## Differences: Trunk vs wasm-pack

### Trunk (current setup)
- ✅ All-in-one solution (build + serve + hot reload)
- ✅ Automatically handles CSS, assets
- ✅ Built-in dev server
- ❌ Requires Trunk.toml config

### wasm-pack
- ✅ Standard WebAssembly tooling
- ✅ More control over build process
- ✅ Can integrate with any web server
- ❌ Requires separate HTTP server
- ❌ No hot reload by default
- ❌ Manual asset management

## Production Build
```powershell
# Optimized build for production
wasm-pack build --target web --release --out-dir pkg
```
