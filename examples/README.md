# cadence-forge examples

The bundled `weekly-packet.yaml` composes outputs from every other forge
tool in the distribution into one Markdown review packet.

```bash
cargo build --release
BIN=./target/release/cadence-forge

# List sections in the spec
$BIN spec sections examples/weekly-packet.yaml

# Render the full packet to stdout
$BIN render examples/weekly-packet.yaml

# Render to a file
$BIN render examples/weekly-packet.yaml --output /tmp/weekly.md
```

## What's bundled

- `examples/weekly-packet.yaml` — the spec with 7 sections
- `examples/sections/` — pre-rendered section content as if produced by
  each forge tool (showback trend, anomaly list, rightsize recommendations,
  commitment portfolio status, unit-econ table, inline summary, inline
  next-steps)

In real use, the section files are produced by running the upstream
forge tools (`showback-forge`, `anomaly-forge`, etc.) and writing their
output to the paths the spec references. A simple shell pipeline in CI
generates everything; cadence-forge composes.
