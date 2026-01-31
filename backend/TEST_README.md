# Authentication Testing

This directory contains test files for the authentication endpoints.

## Files

### `test_auth.http`
REST Client file for VS Code (requires REST Client extension).
- Open the file in VS Code
- Click "Send Request" above each request
- Copy the token from login response and paste it in the `@token` variable for authenticated requests

### `test_auth.ps1`
PowerShell script for automated testing.

**Usage:**
```powershell
# Make sure the server is running first
cargo run

# In another terminal, run the test script
.\test_auth.ps1
```

## Manual Testing with curl

### Register a user:
```bash
curl -X POST http://localhost:3000/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","email":"test@example.com","password":"password123"}'
```

### Login:
```bash
curl -X POST http://localhost:3000/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"password123"}'
```

### Get profile (replace TOKEN with actual token):
```bash
curl -X GET http://localhost:3000/api/auth/profile \
  -H "Authorization: Bearer TOKEN"
```

## Setup

1. Make sure PostgreSQL is running
2. Set up the database and run migrations
3. Start the server: `cargo run`
4. Run tests using any of the methods above
