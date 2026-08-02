# AGENTS.md

See `CLAUDE.md` for full design.

## Quick rules

- Renderer is pure: `(PacketSpec, spec_path) → String`.
- Section source types: `inline`, `file`, `json_file`, `forge_output`.
- Path resolution is relative to the spec file.
- Don't run upstream forge tools in v0.1 — file hand-off only.
- Output format is Markdown. No HTML / PDF / RTF.
- Edition 2024, Rust 1.89+. Consumes forge-core.
- No real organization-specific values in this public repo, ever.
