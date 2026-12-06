# Schema contracts (006)

Kit bases in `iopp.models` separate tolerant provider DTOs from strict internal models.

## Provider layer (`api/client/models/`)

- Subclass `ProviderModel` for every vendor DTO (including OpenAPI codegen output).
- Use wire `str` for enum-like fields; map via `map_provider_enum` in `api/mapping/`.
- Undeclared JSON properties are preserved in `model_extra` and must not crash parse.

## Domain layer (`domain/contracts/`)

- Subclass `DomainModel` for internal value objects (`extra="forbid"`).
- Use `DomainPatch` for partial updates with explicit optional fields only.
- Domain code must not import provider DTO modules.

## Mapping errors

Raise `MappingError` subclasses from `api/mapping/` for semantic gaps after tolerant parse.
Reserve Pydantic `ValidationError` for boundary parse and strict internal validation.

Mapper workflows (inbound/outbound, enums, tests): [mapping.md](../l3-mapping/mapping.md).

## API revision

Mix `ApiRevisionFields` into provider settings; transport client factories apply revision
headers or default query params via `merge_revision_metadata`.