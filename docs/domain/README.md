# Domain

Provider folder **`domain/`**: internal contracts, **apply**, ownership policy, sync state, crosswalk ports, and erasure hooks. Must not import `api.*` or `iopp.transport`.

| Doc | Feature |
| --- | --- |
| [lifecycle-controls.md](lifecycle-controls.md) | **010** — manifest, direction gating, kill switches |
| [ownership-policy.md](ownership-policy.md) | **011** — YAML policy, echo suppression |
| [crosswalk-operations.md](crosswalk-operations.md) | **009** / **021** — ID map store and operations |
| [migration-cutover.md](migration-cutover.md) | **012** — parity, cutover, read routes |
| [legacy-staging.md](legacy-staging.md) | **015** — legacy read helpers |
| [model-history.md](model-history.md) | **013** / **022** — change history and erasure |
| [operator-review.md](operator-review.md) | **018** — parity and conflict admin (Django) |

Direction runbooks: [l4-services/README.md](../l4-services/README.md).