# Drake Stapleton: Freedom Fighter, AI Architect & Operator

The personal project record of Drake Stapleton: production orchestration, GPU systems, model training, research, and Atlas.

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

GitHub Pages deploys `dist/` automatically from `main` via `.github/workflows/pages.yml` (`www.drakestapleton.com`).

Public conversation submissions on `/interest` require explicit consent, include a honeypot field, and involve zero site analytics or ad trackers.

## Credit

Atlas Symphony was designed, named, and first operated by Drake Stapleton on 30 July 2026.
