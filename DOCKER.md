# Docker Compose for Full-Stack Rust Todo App

## Quick Start

**Start everything:**
```powershell
.\start.ps1
```

**Or manually:**
```powershell
docker-compose up --build -d
```

## Services

- **Frontend**: http://localhost:8080
- **Backend API**: http://localhost:3000
- **PostgreSQL**: localhost:5432

## Commands

```powershell
# View logs
docker-compose logs -f

# View specific service logs
docker-compose logs -f backend
docker-compose logs -f frontend
docker-compose logs -f postgres

# Stop services
docker-compose down

# Stop and remove volumes (database data)
docker-compose down -v

# Rebuild specific service
docker-compose up --build -d backend

# Restart service
docker-compose restart backend
```

## Environment Variables

Edit `docker-compose.yml` to change:
- Database credentials
- JWT secret
- Ports

## Database Migrations

Migrations run automatically on first startup from `backend/migrations/` folder.

## Troubleshooting

**Backend can't connect to database:**
```powershell
docker-compose logs postgres
docker-compose restart backend
```

**Frontend not loading:**
```powershell
docker-compose logs frontend
docker-compose restart frontend
```

**Port conflicts:**
Edit ports in `docker-compose.yml`:
```yaml
ports:
  - "8081:80"  # Change 8080 to 8081
```

## Production

For production, update:
1. Change JWT_SECRET in docker-compose.yml
2. Use stronger database password
3. Add TLS/SSL certificates
4. Use production-ready database backup strategy
