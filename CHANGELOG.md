# Changelog

All notable changes to `sorane-typeset` and `@sorane/typeset` are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - 2026-12-27

- `font`: Added pure-Rust WOFF and WOFF2 font container decoding (`wuff` `0.2`) in `FontBundle::add_font`, `FontBundle::add_named_font`, inline `@font-face` `data:` URIs, CLI, and `@sorane/typeset` WebAssembly bindings.
- `layout`: Added row-band pagination across pages and columns for tall `taffy` Flex/Grid containers in `layout_taffy_container` (preserving `break-inside: avoid` keep-together behavior).
- `ja` / `vertical`: Expanded Unicode UAX #50 upright ranges (enclosed/CJK-compat/symbol blocks), added `hanging-punctuation: first` (opening bracket hang) and `hanging-punctuation: last` closing bracket support, supported inline formatting elements (`<strong>`, `<u>`, `<a>`, `<span>`, etc.) inside `.sorane-warichu`, and fixed multi-column `vertical-rl` footnote wrapping width (`page_content_w`).
- `css`: Added `text-underline-offset`, `text-decoration-thickness`, and `margin-trim` (`block` / `block-start` / `block-end`).
- `pdf`: Deduplicated identical `krilla::Font` faces in `pdf.rs` to avoid duplicate embedded font streams.
- `wasm`: Added explicit font/HTML input validation diagnostics in `crates/sorane-typeset/wasm/loader.mjs` and documented browser WOFF2 and Cloudflare Workers `wasmBytes` usage in `crates/sorane-typeset/wasm/README.md`.
- `refactor` / `chore`: Modularized `inline.rs` into `inline/{mod,color,ruby}.rs` and updated Cargo, npm, and CI dependencies.

## [0.3.2] - 2026-12-27

- Extracted `sorane-typeset`, `@sorane/typeset`, legislative typesetting fixtures, and CSS Paged Media conformance specs from [`sorane-dev/mark`](https://github.com/sorane-dev/mark) into a dedicated repository (`sorane-dev/typeset`) with preserved git history, standalone `Cargo.lock`, and independent CI/release/crates.io workflows.
- Updated `dev-dependencies` from `sorane-gov-xml` `0.12` to `sorane-xml` `0.14` and decoupled `sorane-mark` to a crates.io dependency (`0.14`).
- Included `assets/jp-diet-bill.css` and `assets/legislation.css` required by `scripts/compare-legislation-body.py` and legislative typesetting examples.
- Updated standalone repository documentation links (`docs/css-typesetting-spec.md`, `crates/sorane-typeset/README.md`).

## [0.3.1] - 2026-12-25

- `font` / `pdf` / `layout`: Added `hardened_usvg_options` blocking local filesystem reads via `<image href="...">` and nested SVG/SVGZ data URIs while allowing bounded inline raster images up to 8 MiB.
- `webpub`: Added `canonicalize`-based directory containment and regular-file validation in `resolve_contained_file` to prevent symlink escapes.
- `math`: Bounded MathML recursion depth (`MAX_MATHML_DEPTH = 128`) and converted `find_math_node` to iterative traversal.
- Prior release history (v0.1.0–v0.3.1) is preserved in [`sorane-dev/mark/CHANGELOG.md`](https://github.com/sorane-dev/mark/blob/main/CHANGELOG.md) and in this repository's git log.
