# Mapping layer (L3)

Provider folder **`api/mapping/`**: pure translation between tolerant provider DTOs (`api/client/models/`) and internal shapes (`domain/contracts/`). No HTTP, databases, or `domain/apply/`.

Feature **006** (`iopp.models`) supplies bases and helpers; this guide covers how generated and hand-written providers use them.

## Responsibilities

| L3 mapping | Not mapping |
| --- | --- |
| `to_domain(dto) -> DomainModel` | Parsing raw JSON (L2 client / `ProviderModel`) |
| `to_create_params(command) -> Provider*Params` | Calling the provider API (L4 services) |
| `to_update_params(...)`, webhook payload → domain | Persisting or owning fields (`domain/apply/`, **011** policy) |
| Enum wire strings → internal `StrEnum` | Retries, errors, pagination (L1 transport) |

Services in `api/inbound/*` and `api/outbound/*` call **client facades + mappers**; import-linter forbids importing `api.client.models` from service modules (see generated `ARCHITECTURE.md`).

## Layout and naming

One module per resource, mirroring `api/client/` and `domain/contracts/`:

```text
api/mapping/
  contacts.py    # to_domain, to_create_params, to_update_params, …
  deals.py
```

| Function | Direction | Input → output |
| --- | --- | --- |
| `to_domain` | Inbound (pull / receive) | Provider DTO → `domain.contracts` model |
| `to_create_params` | Outbound push | Command → provider create params DTO |
| `to_update_params` | Outbound push | Command / patch → provider update params DTO |

Naming follows blueprint §4: plain internal nouns on domain types; `<Provider><Resource>` on DTOs. Tests: `tests/unit/mapping/test_<resource>_maps_<behaviour>.py` (offline, no I/O).

## Inbound flow

1. L2 client parses HTTP/webhook JSON into a tolerant `ProviderModel` (`extra="allow"`).
2. Mapper reads DTO fields and builds a strict `DomainModel` (`extra="forbid"`).
3. L4 pull/receive passes the internal model to `domain/apply/` (ownership and echo suppression run there — see [ownership-policy.md](../domain/ownership-policy.md)).

Mappers should translate semantics completely (including `UNKNOWN` enum members); they do **not** drop non-owned fields — apply and policy evaluators do that using `allowed_inbound_fields()`.

## Outbound flow

1. L4 push receives a `domain/contracts` command (for example `UpsertContact`).
2. Mapper builds `HubSpotContactCreateParams` / update params for the client.
3. `allowed_outbound_fields()` and `allowed_model_operation()` run in the service **before** the client call, not inside the mapper.

Keep mappers pure so push/receive tests can assert params without network.

## Enums and unknown wire values

Store enum-like provider fields as wire `str` on DTOs. Map in L3 with `map_provider_enum` from `iopp.models`:

```python
from iopp.models import map_provider_enum

stage = map_provider_enum(dto.lifecycle_stage, STAGE_TABLE, default=LifecycleStage.UNKNOWN)
```

Contract: unrecognized or empty wire values map to `default` (usually `UNKNOWN`); **do not raise** for unknown codes. Spec: `specs/006-tolerant-schema-contracts/contracts/enum-mapping.md`.

## Errors: `MappingError` vs `ValidationError`

| Situation | Raise |
| --- | --- |
| Malformed JSON at HTTP boundary | Pydantic `ValidationError` on `ProviderModel` parse (L2) |
| Required semantic field missing after tolerant parse | `RequiredFieldMissing` |
| Known discriminant with no handler | `UnsupportedVariant` |
| Other unrecoverable translation | `SemanticMappingError` |
| Strict internal model build | Pydantic `ValidationError` on `DomainModel` |

Subclasses live in `iopp.models.errors`. Services treat `MappingError` as a dead-letter or quarantine path, not as transport retries.

DTO/base rules: [schema-contracts.md](../l2-client/schema-contracts.md).

## Testing

- **Default CI:** pure mapper tests under `tests/unit/mapping/` (scaffold ships `test_sample_mapper.py`).
- **Client replay:** L2 [fixture-replay.md](../l2-client/fixture-replay.md) validates HTTP; mapping tests take parsed DTOs or dict fixtures without `MockTransport`.
- Prefer table-driven cases for enum tables, blank vs omitted fields, and unknown provider properties preserved in `model_extra`.

## References

- `specs/006-tolerant-schema-contracts/contracts/enum-mapping.md`
- `specs/005-provider-integration-scaffold/contracts/import-contracts.md` — `services_no_dtos`
- [ownership-policy.md](../domain/ownership-policy.md) — field rules after mapping
- [scaffold.md](../scaffold.md) — generated tree and offline pytest layout