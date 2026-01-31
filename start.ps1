# Docker Compose Startup Script for Full-Stack Rust Todo App

Write-Host "ðŸš€ Starting Full-Stack Rust Todo Application..." -ForegroundColor Cyan
Write-Host ""

# Check if Docker is running
$dockerRunning = docker info 2>$null
if (-not $dockerRunning) {
    Write-Host "âŒ Docker is not running. Please start Docker Desktop first." -ForegroundColor Red
    exit 1
}

Write-Host "âœ… Docker is running" -ForegroundColor Green
Write-Host ""

# Build and start containers
Write-Host "ðŸ“¦ Building and starting containers..." -ForegroundColor Yellow
docker-compose up --build -d

if ($LASTEXITCODE -eq 0) {
    Write-Host ""
    Write-Host "âœ… All services started successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "ðŸŒ Application URLs:" -ForegroundColor Cyan
    Write-Host "   Frontend:  http://localhost:8080" -ForegroundColor White
    Write-Host "   Backend:   http://localhost:3000" -ForegroundColor White
    Write-Host "   Database:  localhost:5432" -ForegroundColor White
    Write-Host ""
    Write-Host "ðŸ“Š View logs:" -ForegroundColor Cyan
    Write-Host "   docker-compose logs -f" -ForegroundColor White
    Write-Host ""
    Write-Host "ðŸ›‘ Stop services:" -ForegroundColor Cyan
    Write-Host "   docker-compose down" -ForegroundColor White
    Write-Host ""
}
else {
    Write-Host ""
    Write-Host "âŒ Failed to start services. Check logs with:" -ForegroundColor Red
    Write-Host "   docker-compose logs" -ForegroundColor White
    Write-Host ""
    exit 1
}

