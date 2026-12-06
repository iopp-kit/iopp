# Lifecycle controls

The shared `iopp.lifecycle` module is the single typed runtime surface for provider lifecycle
metadata, direction gating, and migrating-provider contract inputs.

## What providers declare

Each generated or hand-written provider `manifest.py` should export one validated
`ProviderManifest` value:

```python
from iopp.lifecycle import Direction, Lifecycle, ProviderManifest

MANIFEST = ProviderManifest(
    provider_name="example",
    lifecycle=Lifecycle.MIGRATING,
    directions=frozenset({Direction.PULL, Direction.PARITY}),
)
```

Keep `PROVIDER_NAME`, `LIFECYCLE`, and `DIRECTIONS` as simple aliases derived from `MANIFEST`
when a consumer still expects them.

## Validation flow

- Provider packages own the human-edited `manifest.py`.
- Startup code imports `MANIFEST` and fails fast on:
  - unknown lifecycle values
  - unknown direction values
  - duplicate direction declarations
- `iopp.lifecycle` stays provider-agnostic and does not import provider DTOs, services, or
  framework-specific flag implementations.

## Runtime gating

Application adapters should parse settings or database rows into `LifecycleSwitchSnapshot`,
then call the pure runtime helpers:

- `direction_state()` returns a typed `DirectionState` with reason
  `not_declared`, `global_stop`, `direction_disabled`, or `enabled`.
- `direction_enabled()` returns the boolean eligibility shortcut.
- `read_source()` returns `ReadSource.LEGACY` by default for migrating providers and `None`
  for non-migrating providers.
- `parity_mode()` returns `ParityMode.DISABLED` by default for migrating providers and `None`
  for non-migrating providers.

The shared kit owns the typed contract and evaluation logic. Application repos own switch
persistence, audit trails, admin UIs, and incident procedures that decide when to flip those
values.

## Lifecycle-derived contracts

Use `lifecycle_contract_input()` or `lifecycle_contract_inputs()` when generating or validating
architecture rules from provider manifests.

- `Lifecycle.MIGRATING` yields `requires_leaf_rule=True`.
- `Lifecycle.PARALLEL` and `Lifecycle.PERMANENT` yield `requires_leaf_rule=False`.
- Allowed directions come directly from `manifest.directions`; do not maintain a second manual
  list for rule generation.

`tools/verify_migrating_isolation.py` is the kit-side example consumer: it loads
`manifest.py`, derives `LifecycleContractInput`, and checks whether the generated
`.importlinter` file matches that lifecycle state.
