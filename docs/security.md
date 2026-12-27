# Security

Capability demo.

## AuthN / AuthZ

None. Simulated Analyst View chrome only. Do not present this snapshot as an accredited production enclave.

## Crypto

No application cryptography. Transport is GitHub Pages HTTPS.

## Logging and redaction

Local Audit Trail records DomainEvent summaries (WorkOrderOpened, CrewAssigned). No secrets, tokens, or PII exist to redact.

## FIPS mode

Not applicable.

## Supply chain

Pinned `Cargo.lock` and `web/package-lock.json`. `deny.toml` blocks copyleft. SBOM written to `sbom/` at milestone.
