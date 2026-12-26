# Security Policy

## Supported Versions

Security updates are applied to the latest `0.3.x` release on `main`.

## Reporting a Vulnerability

Please report security vulnerabilities privately through GitHub Security Advisories for `sorane-dev/typeset`, rather than opening a public issue.

Include:
- Affected crate/package (`sorane-typeset`, `sorane-typeset` CLI, or `@sorane/typeset` Wasm)
- Minimal reproduction input (HTML/CSS/SVG/MathML/WebPub) and feature flags
- Expected vs. actual behavior

## Security Boundaries

- **SVG & raster images**: Embedded `<svg>` rendering uses `hardened_usvg_options`, blocking local filesystem reads via `<image href="...">` and nested SVG/SVGZ data URIs while allowing bounded inline raster images (<= 8 MiB).
- **WebPub manifests**: `render_webpub_directory_to_pdf` enforces `canonicalize`-based directory containment and regular-file checks against symlink escapes.
- **No implicit host font scanning in libraries**: `FontBundle` requires explicit font bytes; `--auto-fonts` is restricted to the CLI binary boundary.
- **Bounded MathML**: MathML parsing enforces `MAX_MATHML_DEPTH = 128` and iterative traversal.
