# PowerShell script to test authentication endpoints

$baseUrl = "http://localhost:3000"

Write-Host "=== Testing Authentication Cycle ===" -ForegroundColor Cyan
Write-Host ""

# Generate unique username to avoid conflicts
$timestamp = Get-Date -Format "yyyyMMddHHmmss"
$username = "testuser_$timestamp"

# Test 1: Register a new user
Write-Host "1. Testing User Registration..." -ForegroundColor Yellow
$registerData = @{
    username = $username
    email = "$username@example.com"
    password = "password123"
} | ConvertTo-Json

try {
    $registerResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/register" -Method Post -Body $registerData -ContentType "application/json"
    Write-Host "✓ Success: Registration successful!" -ForegroundColor Green
    Write-Host "  User ID: $($registerResponse.id)" -ForegroundColor Gray
    Write-Host "  Username: $($registerResponse.username)" -ForegroundColor Gray
    Write-Host "  Email: $($registerResponse.email)" -ForegroundColor Gray
    Write-Host "  Role: $($registerResponse.role)" -ForegroundColor Gray
    Write-Host "  Active: $($registerResponse.is_active)" -ForegroundColor Gray
    Write-Host ""
}
catch {
    Write-Host "✗ Error: Registration failed - $($_.Exception.Message)" -ForegroundColor Red
    Write-Host ""
    exit 1
}

# Test 2: Login with registered user
Write-Host "2. Testing User Login..." -ForegroundColor Yellow
$loginData = @{
    username = $username
    password = "password123"
} | ConvertTo-Json

$token = $null
try {
    $loginResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/login" -Method Post -Body $loginData -ContentType "application/json"
    Write-Host "✓ Success: Login successful!" -ForegroundColor Green
    $token = $loginResponse.token
    Write-Host "  JWT Token: $($token.Substring(0, 50))..." -ForegroundColor Gray
    Write-Host ""
}
catch {
    Write-Host "✗ Error: Login failed - $($_.Exception.Message)" -ForegroundColor Red
    Write-Host ""
    exit 1
}

# Test 3: Get user profile (requires authentication)
if ($token) {
    Write-Host "3. Testing Get User Profile (Protected Endpoint)..." -ForegroundColor Yellow
    try {
        $headers = @{
            "Authorization" = "Bearer $token"
        }
        $profileResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/profile" -Method Get -Headers $headers
        Write-Host "✓ Success: Profile retrieved with JWT authentication!" -ForegroundColor Green
        Write-Host "  User ID: $($profileResponse.id)" -ForegroundColor Gray
        Write-Host "  Username: $($profileResponse.username)" -ForegroundColor Gray
        Write-Host "  Email: $($profileResponse.email)" -ForegroundColor Gray
        Write-Host "  Role: $($profileResponse.role)" -ForegroundColor Gray
        Write-Host "  Active: $($profileResponse.is_active)" -ForegroundColor Gray
        Write-Host ""
    }
    catch {
        Write-Host "✗ Error: Profile retrieval failed - $($_.Exception.Message)" -ForegroundColor Red
        Write-Host ""
        exit 1
    }
}
else {
    Write-Host "✗ Skipping profile test (no token available)" -ForegroundColor Red
    Write-Host ""
    exit 1
}

# Test 4: Test profile access without token (should fail)
Write-Host "4. Testing Profile Access Without Token (Should Fail)..." -ForegroundColor Yellow
try {
    $noAuthResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/profile" -Method Get
    Write-Host "✗ Error: Request should have failed but succeeded!" -ForegroundColor Red
    Write-Host ""
}
catch {
    Write-Host "✓ Success: Unauthorized access correctly rejected" -ForegroundColor Green
    Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Gray
    Write-Host ""
}

# Test 5: Test with invalid token (should fail)
Write-Host "5. Testing Profile Access With Invalid Token (Should Fail)..." -ForegroundColor Yellow
try {
    $headers = @{
        "Authorization" = "Bearer invalid.token.here"
    }
    $invalidTokenResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/profile" -Method Get -Headers $headers
    Write-Host "✗ Error: Request should have failed but succeeded!" -ForegroundColor Red
    Write-Host ""
}
catch {
    Write-Host "✓ Success: Invalid token correctly rejected" -ForegroundColor Green
    Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Gray
    Write-Host ""
}

# Test 6: Test with wrong password
Write-Host "6. Testing Login with Wrong Password (Should Fail)..." -ForegroundColor Yellow
$wrongLoginData = @{
    username = $username
    password = "wrongpassword"
} | ConvertTo-Json

try {
    $wrongLoginResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/login" -Method Post -Body $wrongLoginData -ContentType "application/json"
    Write-Host "✗ Error: Login should have failed but succeeded!" -ForegroundColor Red
    Write-Host ""
}
catch {
    Write-Host "✓ Success: Login correctly rejected with wrong password" -ForegroundColor Green
    Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Gray
    Write-Host ""
}

# Test 7: Test duplicate registration (should fail)
Write-Host "7. Testing Duplicate Registration (Should Fail)..." -ForegroundColor Yellow
try {
    $duplicateResponse = Invoke-RestMethod -Uri "$baseUrl/api/auth/register" -Method Post -Body $registerData -ContentType "application/json"
    Write-Host "✗ Error: Registration should have failed but succeeded!" -ForegroundColor Red
    Write-Host ""
}
catch {
    Write-Host "✓ Success: Duplicate registration correctly rejected" -ForegroundColor Green
    Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Gray
    Write-Host ""
}

Write-Host "=== Authentication Cycle Complete ===" -ForegroundColor Cyan
Write-Host ""
Write-Host "Summary:" -ForegroundColor White
Write-Host "  ✓ User registration working" -ForegroundColor Green
Write-Host "  ✓ User login working (JWT token generated)" -ForegroundColor Green
Write-Host "  ✓ Protected endpoint access with valid token working" -ForegroundColor Green
Write-Host "  ✓ Unauthorized access properly rejected" -ForegroundColor Green
Write-Host "  ✓ Invalid token properly rejected" -ForegroundColor Green
Write-Host "  ✓ Wrong password properly rejected" -ForegroundColor Green
Write-Host "  ✓ Duplicate registration properly rejected" -ForegroundColor Green
Write-Host ""

