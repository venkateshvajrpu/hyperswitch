-- Local onboarding seed, applied by migration_runner after DB migrations.
--
-- The bleeding-edge `hyperswitch-router:standalone` image validates a `payment_callback` config
-- row for every tenant at startup. If it's missing the server panics:
--   "Required config payment_callback is missing ... for tenant public"
-- The default seed scripts don't create it (main is ahead of them), so we seed it here.
INSERT INTO configs (key, config)
VALUES ('payment_callback', '{"mode":"migration"}')
ON CONFLICT (key) DO UPDATE SET config = EXCLUDED.config;
