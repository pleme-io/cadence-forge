# cadence-forge — Claude / agent guidance

## What this repo is

The composition layer of the FinOps forge distribution. Takes a packet
spec (YAML) declaring sections + section sources, renders a Markdown
review packet. The orchestrator that turns a directory full of
forge-tool outputs into one document a human can read in 5 minutes.

**Open source under MIT.** Generic framework; real packet specs (which
sections / what cadence) live in private overlays.

## Architecture

Two-module crate. `spec.rs` parses the YAML; `render.rs` is the pure
renderer over `(PacketSpec, spec_path) → String`. v0.1 doesn't invoke
upstream forge tools itself — it expects their outputs to exist as
files. The recipe is a CI / shell pipeline:

```
forge-tool A → section-A.txt
forge-tool B → section-B.txt
cadence-forge render packet.yaml → packet.md
```

This separation keeps cadence-forge independent of upstream-tool
versions / availability. A future v0.2 will add an "invoke" mode that
runs upstream tools directly.

## Module map

- `src/main.rs` — clap CLI: `render`, `spec sections/print`.
- `src/spec.rs` — `PacketSpec` + `Section` + `Source` enum. YAML loader.
- `src/render.rs` — Markdown renderer. Pure function. Tests live here.

## Invariants

1. **Renderer is pure** — `(spec, spec_path) → String`. No clock other
   than the `Generated:` timestamp (which uses `Utc::now()` in the
   header). Tests cover the structure, not the timestamp.
2. **Section sources fall back gracefully.** A missing file errors;
   the partial packet is not emitted. Don't soft-fail — a partial
   weekly packet is worse than no packet.
3. **Path resolution is relative to the spec file.** Same convention
   as unit-econ-forge and lifecycle-forge.
4. **`forge_output` sections wrap in ``` blocks** and prepend a
   `_Source:_` line for attribution. This keeps the packet
   visually-clean while making the tool that produced each section
   discoverable.
5. **Markdown is the output format.** Confluence / Slack / GitHub /
   email all consume Markdown directly or through near-trivial
   conversions. Don't add a separate HTML / RTF / PDF target.

## When extending

- **New source type** — add to the `Source` enum + handler in `render.rs`.
  Likely candidates: `command` (run a command and capture its output),
  `url` (fetch and embed), `template` (apply a handlebars-ish
  substitution).
- **`invoke` subcommand** (v0.2) — runs the upstream forge tools
  itself based on a richer spec, then composes. The spec.rs schema
  already supports this via the `tool:` field on `forge_output`.
- **Confluence publish target** — separate output flag that writes via
  the atlassian MCP. Don't bake into the renderer; new output adapter.

## Don't

- Don't run upstream forge tools in v0.1. The hand-off via files is
  intentional — keeps cadence-forge stable when upstream tools
  evolve.
- Don't commit organization-specific packet specs to this repo.
- Don't render to HTML or PDF. Markdown only; consumers convert.
- Don't widen the spec schema for one-off needs. Composable section
  types beat domain-specific ones.
