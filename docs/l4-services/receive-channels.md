# Alternate receive channels

Shared intake contracts for **file drops** and **streams** on top of the webhook inbox from feature **003**. Webhook HTTP verification stays in `iopp.receive.receive`; alternate mechanisms use `iopp.receive.channels` and the same durable inbox state (`iopp.state.inbox`) dedupe rules.

## Channels

| `ReceiveChannel` | When to use | Integration folder |
| --- | --- | --- |
| `webhook` | Provider POSTs signed HTTP deliveries | `api/inbound/receive/` (HTTP entry) |
| `file_drop` | Batch upload or drop-folder pickup | `api/inbound/receive/file_drops/` |
| `stream` | Bus or queue consumers | `api/inbound/receive/streams/` |

Declare alternate mechanisms on the provider manifest (`RECEIVE_MECHANISMS` in scaffold output). Scaffold creates mechanism folders only when declared.

## File-drop intake

1. Build a `FileDropDescriptor` with `drop_id`, `integrity_check`, and optional `manifest_ref`.
2. Call `prepare_file_drop_intake` so checksum or manifest authenticity runs **before** inbox put.
3. On success, map to `ReceiveIntakeEnvelope` (`channel=file_drop`) and call `put_intake_envelope`.
4. Duplicate `delivery_id` values dedupe like webhook receive (`PutStatus.DUPLICATE`).

Failed integrity checks MUST NOT call inbox put and MUST NOT log raw payload bodies.

## Stream intake

1. Build a `StreamEventDescriptor` with `partition`, `sequence_hint`, and `event_id`.
2. `delivery_id` is `provider:stream:partition:event_id` (stable across retries).
3. `sequence_hint` is diagnostic metadata only; dedupe remains on `delivery_id`.
4. Hand off to the existing inbox worker claim loop from **003** after put.

Regressive or out-of-order sequence hints SHOULD be quarantined or rejected at the provider integration boundary, not in shared store code.

## Lifecycle gating

Before enqueue, call `evaluate_receive_direction` with the provider manifest and lifecycle switches from **010**. When `allowed` is false, attach the outcome via `envelope_with_gating` and skip inbox put — `put_intake_envelope` returns `IntakePutBlocked`.

## Observability

Bind `direction=receive` and mechanism (`file_drop`, `stream`, or `webhook`) on the operation context from **007**. Log inbox row identifiers and correlation references only — never payload bodies or secrets.

Example structured fields:

- `provider`, `direction=receive`, `mechanism`, `inbox_row_id`, `delivery_id`, `correlation_id`
- For streams: `partition`, `sequence_hint` in envelope metadata (also stored on `InboxRow.intake_metadata` when using `put_intake_envelope`)

## Reconciliation pulls

Alternate receive channels do not replace incremental **pull** backfill when the provider data plane is incomplete. Continue companion pulls per **004** and [webhook-reconciliation.md](webhook-reconciliation.md).

## Scaffold

```bash
python tools/scaffold_provider.py \
  --name example \
  --lifecycle permanent \
  --directions pull,receive,push \
  --receive-mechanisms file_drop,stream
```

See [scaffold.md](../scaffold.md) for the full CLI.

Django HTTP file-drop uploads: [receive-bridges.md](../../../iopp_django/docs/receive-bridges.md) (**019**).