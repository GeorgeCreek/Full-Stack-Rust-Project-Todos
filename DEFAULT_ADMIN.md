# Default Admin User

A default admin user is automatically created when running migrations.

## Default Credentials

- **Username:** `admin`
- **Email:** `admin@localhost.local`
- **Password:** `Admin@2026`

## ⚠️ SECURITY WARNING

**CHANGE THE DEFAULT PASSWORD IMMEDIATELY AFTER FIRST LOGIN!**

The default credentials are publicly documented and should ONLY be used for:
- Initial setup
- Development environments
- Testing

### How to Change Password

1. **Via API:**
```bash
curl -X PUT http://localhost:3000/api/user/password \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"old_password":"Admin@2026","new_password":"YourNewSecurePassword123!"}'
```

2. **Via Frontend:**
- Login with default credentials
- Navigate to profile/settings
- Change password

## For Production Deployments

Before deploying to production:

1. **Remove the default admin** or change credentials via SQL:
```sql
-- Delete default admin
DELETE FROM users WHERE username = 'admin';

-- OR update password
UPDATE users 
SET password_hash = 'YOUR_NEW_BCRYPT_HASH'
WHERE username = 'admin';
```

2. **Create custom admin** with secure credentials during deployment

3. **Use environment variables** for admin credentials in production setup scripts
