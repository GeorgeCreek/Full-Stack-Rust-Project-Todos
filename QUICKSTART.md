# Quick Start Guide

## 1. Install Trunk (Yew build tool)
```powershell
cargo install trunk
```

## 2. Add WebAssembly target
```powershell
rustup target add wasm32-unknown-unknown
```

## 3. Install Tailwind CSS (requires Node.js)
If you don't have Node.js, download from: https://nodejs.org/

```powershell
cd frontend
npm init -y
npm install -D tailwindcss
```

## 4. Start Backend Server
```powershell
# Terminal 1
cd backend
cargo run
```

## 5. Start Frontend Dev Server
```powershell
# Terminal 2
cd frontend
trunk serve --open
```

The frontend will open at http://localhost:8080
The backend API runs at http://localhost:3000

## What's Ready

✅ **Backend:**
- JWT Authentication (register, login, profile)
- Todo CRUD operations
- CORS enabled for frontend
- All routes tested and working

✅ **Frontend:**
- Yew framework setup
- Tailwind CSS styling
- Router with 4 pages (Home, Login, Register, Todos)
- API client service
- Navbar component

## Next Steps

After running `trunk serve`, you'll see the UI but forms won't work yet. You need to:
1. Add event handlers for forms
2. Implement authentication state management
3. Store JWT token in localStorage
4. Wire up todos CRUD with backend

Would you like me to implement the form handlers and authentication state next?
