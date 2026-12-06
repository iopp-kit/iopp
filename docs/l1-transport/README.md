# L1 — Transport

Kit module [`iopp.transport`](../../src/iopp/transport/) (feature **001**): single `httpx2` import site, timeouts, retries, rate limits, circuit breaker, pagination, and `IntegrationError` classification.

Provider packages add **L2** `api/client/` on top of kit clients; `transport/client.py` is the L1 HTTP factory, not `api/client/`.

| Doc | Feature |
| --- | --- |
| [observability-runbook.md](observability-runbook.md) | **007** — correlation IDs, log keys, httpx child spans |

Code reference: [`src/iopp/transport/README.md`](../../src/iopp/transport/README.md). Errors and HTTP mapping: [taxonomy.md](../taxonomy.md#integration-error-taxonomy).