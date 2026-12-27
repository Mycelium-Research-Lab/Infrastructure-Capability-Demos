# RUNBOOK.md

Capability demo.

Build, test, and operate the Public Infrastructure and Utilities console. No secrets.

## Toolchain

- Rust 1.83.0 (`rust-toolchain.toml`) plus `wasm32-unknown-unknown`
- `wasm-pack` 0.13.1
- Node 22 and npm

## Local build

```bash
wasm-pack build --target web --out-dir web/pkg --release
cd web
npm ci
npm run typecheck
npm test
PAGES_BASE=/Infrastructure-Capability-Demos/ npm run build
```

Preview:

```bash
cd web
npx vite preview --host 127.0.0.1 --port 4173
```

Open http://127.0.0.1:4173/Infrastructure-Capability-Demos/

## Tests

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cd web && npm test && npx playwright install chromium && npm run test:e2e
```

## Pages artifact

Vite writes `site/`. `scripts/check-pages-404.mjs` must report zero 404s under `/Infrastructure-Capability-Demos/`.

## SBOM and TREE

```bash
node scripts/generate-sbom.mjs
node scripts/generate-tree.mjs
```

## Air-gap note

After `npm ci` and `cargo fetch`, the built `site/` directory is the offline snapshot. The running console makes no further network calls.

Vendor the Rust crate graph (checksums in `Cargo.lock`):

```bash
mkdir -p vendor
cargo vendor --locked vendor
```

Offline Rust test after vendor:

```bash
cargo test --offline --frozen
```

Supply-chain gate:

```bash
cargo deny check
```
