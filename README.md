# Drake Stapleton: Engineer

The personal project record of Drake Stapleton: building a Machine-Native Habitat for deterministic AI self-play on bare Grace Blackwell silicon, pure seeded Omega (`OM-2`), compiled native inference, formal Lean 4 proofs, and Atlas.

The work compounds across four loops: verifiable-reward self-play (`OMSC01` capsules, Lean 4 proofs, killed broken-model mutants), trustless distributed verification (`omega-droid-net`), permissionless open math/coding/optimization scoreboards (Covering Arrays, LABS, Legendre pairs, Erdos bounds, FMM, QECC, TSPLIB95), and sealed zero-C bare-metal silicon appliances. Non-negotiable epistemic floor across all proof repos: `sorry_count: 0`, `native_decide_count: 0`, `-DwarningAsError=true`, `axioms: [propext, Classical.choice, Quot.sound]` (or `[]`), mandatory load-bearing broken-model negative controls refuted (`broken_model_controls: verified`, `neg_ctrl_*` mutation kills), multi-node bit-exact parity, `XID_DELTA=0` on live silicon, and explicit `OPEN` / `NOT_RUN` / `NOT_QUALIFIED` boundaries. Nothing for sale, no login, no trackers.

Open to good conversation and research partnerships that advance what our generation can build with AI.

Live: [https://www.drakestapleton.com/](https://www.drakestapleton.com/)
Conversation: [https://www.drakestapleton.com/interest](https://www.drakestapleton.com/interest)

## Stack

- **Static Site Generator (`crates/site-builder`, Rust 2021):** Emits 36 pre-rendered static HTML pages plus root static assets, `sitemap.xml`, and `robots.txt` using `maud`, `pulldown-cmark`, and `serde_json`.
- **Runtime Server (`crates/site-server`, Rust 2021):** Optional Axum server caching all 36 pre-rendered HTML routes in RAM, serving root static files (`favicon.svg`, `og.png`, `og-card.svg`, `llms.txt`, `robots.txt`, `sitemap.xml`, `CNAME`), and exposing `/api/health`, `/api/live/stream` (SSE), `/api/live/telemetry`, and `/api/chat`.
- **Zero Trackers and Zero Frontend Libraries:** Pure system typography, hand-written CSS (`style.css`, `reader.css`, `engine.css`, `interest.css`), and zero-dependency vanilla JS (`public/js/showcase.js`) with progressive enhancement.

## Local development and release

```bash
cargo test --manifest-path crates/site-builder/Cargo.toml
cargo test --manifest-path crates/site-server/Cargo.toml
cargo run --release --manifest-path crates/site-builder/Cargo.toml -- build dist
cargo run --manifest-path crates/site-builder/Cargo.toml -- verify dist
```

To run the optional live Axum server against the generated `dist/` output:

```bash
DIST_DIR=dist PORT=18090 cargo run --release --manifest-path crates/site-server/Cargo.toml
```

## Verification invariants

`site-builder` verifies all 36 emitted HTML routes, all 8 root static files (`CNAME`, `.nojekyll`, `favicon.svg`, `og.png`, `og-card.svg`, `llms.txt`, `sitemap.xml`, `robots.txt`), matching metadata from `site-metadata.json`, zero Google Fonts or third-party tracking scripts, zero HTMX or external JS frameworks, and zero em/en dashes.

## Hosting

Served from the Raspberry Pi 5 pure-Omega edge (`omega-edge-drake.service` on `hub`, serving `/var/www/drakestapleton.com` alongside `aienos.com`, `interplane.io`, and `hopbot.org`). Deploy built `dist/` files via `rsync` while preserving live `library-stats.json` and `live-soak.json`:

```bash
rsync -avzc --exclude='library-stats.json' --exclude='live-soak.json' dist/ hub:/var/www/drakestapleton.com/
```

Public conversation submissions on `/interest` require explicit consent, include a honeypot field, and involve zero site analytics or ad trackers.

## Credit

Atlas Symphony was designed, named, and first operated by Drake Stapleton on 30 July 2026.
