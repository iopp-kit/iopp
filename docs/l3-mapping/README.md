# L3 — Mapping

Provider folder **`api/mapping/`**: pure functions (`to_domain`, `to_*_params`) between provider DTOs and `domain/contracts/`. No I/O, no `domain/apply/`.

| Doc | Topic |
| --- | --- |
| [mapping.md](mapping.md) | Layout, flows, enums, errors, testing |
| [schema-contracts.md](../l2-client/schema-contracts.md) (**006**) | `ProviderModel` / `DomainModel` bases |
| [ownership-policy.md](../domain/ownership-policy.md) (**011**) | Field ownership after mapping |

Default tests live in `tests/unit/mapping/` on generated providers (see [scaffold.md](../scaffold.md)).