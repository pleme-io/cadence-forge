# cadence-forge

Compose forge-tool outputs into review packets — **open source under MIT**.

`cadence-forge` is Wave 4's third tool — the **composition layer** that
ties the whole FinOps distribution together. It reads a packet spec
(YAML) that declares sections and where each section's content comes
from, and renders a single Markdown document.

## The point

Each `*-forge` tool produces a focused output:
- `attribution-forge` → cost queries
- `showback-forge` → per-team trends
- `anomaly-forge` → alert list
- `rightsize-forge` → resizing recommendations
- `commitment-forge` → portfolio analysis
- `unit-econ-forge` → cost-per-X metrics
- `lifecycle-forge` → cleanup plans

These outputs are usable on their own — but a weekly / monthly /
quarterly review wants them **composed**: TL;DR at top, the most
load-bearing chart next, then drill-downs, then next steps. That's
what cadence-forge does. The output is Markdown, suitable for Slack /
Confluence / GitHub / email.

## Public framework / private config boundary

| What | Where | License |
| --- | --- | --- |
| Binary, spec schema, renderer | pleme-io — public | MIT |
| Real packet specs (which sections, what frequency, who's the audience) | Org's private repo | Proprietary |

## Install

```bash
cargo build --release
./target/release/cadence-forge --help

# via Nix (after publish)
nix run github:pleme-io/cadence-forge -- --help
```

## Usage

```bash
# Render a packet spec to Markdown
cadence-forge render packet.yaml

# Write to a file
cadence-forge render packet.yaml --output /tmp/packet.md

# List sections in a spec
cadence-forge spec sections packet.yaml

# Print the spec back as canonical YAML
cadence-forge spec print packet.yaml
```

## Packet spec

```yaml
id: weekly_finops_packet
title: "Weekly FinOps Review"
audience: engineering + program
cadence: weekly

sections:
  - id: tldr
    heading: Executive Summary
    description: TL;DR for skimmers.
    source:
      type: file
      path: sections/tldr.md

  - id: trend
    heading: Cost-center trend
    source:
      type: forge_output
      path: sections/showback-trend.txt
      tool: showback-forge trend

  - id: anomalies
    heading: Anomalies this week
    source:
      type: forge_output
      path: sections/anomalies.txt
      tool: anomaly-forge detect

  - id: next
    heading: Next steps
    source:
      type: inline
      text: |
        - Item one
        - Item two
```

## Section source types

| `type` | What it does |
| --- | --- |
| `inline` | Use `text:` value as-is in the packet |
| `file` | Read a Markdown file and embed it |
| `json_file` | Read a JSON file and embed in a ```json``` code block |
| `forge_output` | Read a forge-tool's plain output and embed in a ``` block, with attribution |

## How it composes with the other forge tools

The intended workflow (in CI or a `make weekly` recipe):

```bash
# 1. Run each forge tool, capture output to a section file
attribution-forge ingest ... --output /tmp/events.jsonl
showback-forge trend /tmp/events.jsonl --dimension cost_center --period 1mo --periods 4 \
  > sections/cost-trend.txt
anomaly-forge detect /tmp/events.jsonl --rules anomaly-rules.yaml \
  > sections/anomalies.txt
rightsize-forge analyze ... > sections/rightsize.txt
commitment-forge analyze ... > sections/commitment.txt
unit-econ-forge compute ... > sections/unit-econ.txt

# 2. Compose into the weekly packet
cadence-forge render weekly-packet.yaml --output /tmp/weekly.md

# 3. Post wherever (Slack, Confluence, GitHub, email)
```

## Roadmap (post-v0.1)

- Direct forge-tool invocation — cadence-forge runs the upstream tools
  itself instead of requiring pre-rendered files.
- Confluence publish target — render directly to a Confluence page via
  the atlassian MCP.
- Slack / ntfy post — short-form summary to channels.
- Comparison mode — diff this packet vs last week's.

## License

MIT — see `LICENSE`.
