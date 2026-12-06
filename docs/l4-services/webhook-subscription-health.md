# Webhook Subscription Health

- Track `WebhookSubscription.healthy` and `last_verified_at`.
- Recreate provider-side subscriptions with the shared transport client when health checks fail.
- Re-run pull reconciliation if the subscription is recreated after a prolonged outage.
