-- Add default admin user
-- Default credentials: username=admin, password=Admin@2026
-- ⚠️ IMPORTANT: Change this password after first login!

INSERT INTO users (username, email, password_hash, is_active, role, created_at)
VALUES (
    'admin',
    'admin@localhost.local',
    '$2b$10$uhOFeyatTgQ3xCTxTHL8yePCh.rLkwun/LHkgL4L0v0ldyqy2usf2',
    TRUE,
    'admin',
    CURRENT_TIMESTAMP
)
ON CONFLICT (username) DO NOTHING;
