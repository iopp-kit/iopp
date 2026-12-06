# Ownership sync policy

The shared `iopp.policy` package owns typed ownership policy parsing, phase-aware field
evaluation, delete-mode evaluation, and sync-state helpers for echo suppression.

## What providers own

- Keep the reviewed policy file in `domain/policy/ownership.yaml`.
- Call `load_ownership_policy()` at startup to fail fast on invalid declarations.
- Pass mapped internal fields to `allowed_inbound_fields()`, `allowed_outbound_fields()`, and
  `allowed_model_operation()` instead of reimplementing ownership checks inside services.

## Override order

Policy evaluation resolves rules in this order:

1. model-specific field rule
2. provider-default field rule with the same field name
3. model-specific wildcard field rule (`*`)
4. provider-default wildcard field rule (`*`)
5. phase override inside the chosen field rule

Unknown fields stay unknown after that lookup and are returned as typed non-accepted outcomes.

## Omitted, blank, and unknown fields

- **Omitted field**: absent key; no overwrite is inferred.
- **Blank value**: present key with an empty value such as `""`, `null`, `[]`, or `{}`.
  `on_blank` decides whether the value is allowed, dropped, or blocked.
- **Unknown field**: present key with no declared rule after override resolution. The evaluator
  returns a typed dropped outcome instead of silently accepting it.

Inbound evaluation accepts only fields owned by `them` or explicitly shared by policy. Outbound
evaluation filters payloads down to fields we own (or explicitly shared fields that remain
eligible for push).

## Delete and conflict behavior

- `delete_mode: archive` turns a logical delete into an `archive`-allowed outcome.
- `delete_mode: hard` turns a logical delete into a `hard_delete`-allowed outcome.
- `delete_mode: ignore` returns an explicit ignore/dropped outcome.
- `delete_mode: ticket` returns a typed manual-review conflict outcome.

Both-owned fields must declare a conflict mode. Timestamp last-writer-wins is forbidden.

## Sync-state expectations

Store these sync-state values outside `iopp.policy` and pass them back into the pure helpers:

- `last_pushed_hash`: content hash of the most recent mapped payload we pushed out
- `last_pulled_hash`: content hash of the most recent mapped payload we accepted inbound
- `last_change_actor`: actor marker such as `integration:<provider>` for provider-originated changes

`should_push()` returns `False` when the actor marker shows the change already originated from
the provider, or when the outgoing payload hash matches `last_pulled_hash`.

`is_echo()` returns `True` when the inbound payload hash matches `last_pushed_hash`.

## Fixture replay expectations

Representative echo fixtures live under `tests/fixtures/policy/echo/` and should contain mapped
internal payloads, not provider DTOs. Keep these fixtures committed so default CI can prove echo
classification without live APIs.

## Suppression-window caveat

If an application adds a temporary time-window suppression fallback during an incident, keep it in
the app adapter as a documented last resort. Do not replace hash-plus-actor evaluation inside the
shared kit with timestamp heuristics.
