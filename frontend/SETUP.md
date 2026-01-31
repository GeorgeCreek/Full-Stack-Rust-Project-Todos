# Yew Frontend Setup Instructions

## Prerequisites
1. **Install Rust** (already done ✓)
2. **Install Trunk** (Build tool for Yew):
   ```powershell
   cargo install trunk
   ```

3. **Install wasm32 target**:
   ```powershell
   rustup target add wasm32-unknown-unknown
   ```

4. **Install Tailwind CSS** (requires Node.js):
   ```powershell
   npm install -D tailwindcss
   npx tailwindcss init
   ```

## Project Structure
```
frontend/
├── src/
│   ├── main.rs              # App entry & routing
│   ├── components/          # Reusable components
│   │   ├── mod.rs
│   │   └── navbar.rs
│   ├── pages/               # Page components
│   │   ├── mod.rs
│   │   ├── home.rs
│   │   ├── login.rs
│   │   ├── register.rs
│   │   └── todos.rs
│   └── services/            # API client
│       ├── mod.rs
│       └── api.rs
├── styles/
│   └── tailwind.css
├── index.html
├── Cargo.toml
└── tailwind.config.js
```

## Running the Frontend

1. **Start the backend** (in another terminal):
   ```powershell
   cd backend
   cargo run
   ```

2. **Run Trunk dev server**:
   ```powershell
   cd frontend
   trunk serve --open
   ```

The app will be available at `http://localhost:8080`

## Building for Production

```powershell
trunk build --release
```

Output will be in `frontend/dist/`

## Features Included

- ✅ Yew 0.21 with CSR (Client-Side Rendering)
- ✅ Yew Router for navigation
- ✅ Tailwind CSS for styling
- ✅ API client with gloo-net
- ✅ JWT token storage
- ✅ Home, Login, Register, Todos pages
- ✅ Navbar component

## Next Steps

1. Install Trunk and dependencies
2. Enable CORS on backend
3. Run `trunk serve`
4. Implement form handlers and state management
5. Add authentication state context
