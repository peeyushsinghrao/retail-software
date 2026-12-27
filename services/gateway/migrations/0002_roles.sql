-- The application connects as a role that cannot bypass row-level security. Migrations run
-- as a different role. Run this once per environment, as a superuser or the database owner.
-- Supabase: run in the SQL editor, replacing the password.

DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'kosh_app') THEN
    CREATE ROLE kosh_app LOGIN NOBYPASSRLS;
  END IF;
END $$;

GRANT USAGE ON SCHEMA public TO kosh_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO kosh_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO kosh_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO kosh_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT ON SEQUENCES TO kosh_app;
