//! Packet specification. Declares which sections to compose and which
//! forge tool produces each section's data.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PacketSpec {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub audience: Option<String>,
    #[serde(default)]
    pub cadence: Option<String>,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Section {
    pub id: String,
    pub heading: String,
    #[serde(default)]
    pub description: Option<String>,
    pub source: Source,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Source {
    /// Pre-rendered text, supplied inline in the spec.
    Inline { text: String },
    /// Pre-rendered text or markdown read from a file.
    File { path: PathBuf },
    /// Wrap JSON content (from a forge tool's `--format json` output)
    /// in a code block.
    JsonFile { path: PathBuf },
    /// Drop a Markdown-rendered output of one of the known forge tools
    /// (e.g., `attribution-forge query`, `showback-forge trend`).
    /// The packet builder doesn't invoke the tool — that's the caller's
    /// responsibility. This shape just renders the pre-computed text
    /// with appropriate framing.
    ForgeOutput { path: PathBuf, tool: String },
}

pub fn load(path: &Path) -> Result<PacketSpec> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("reading packet spec from {}", path.display()))?;
    let spec: PacketSpec = serde_yaml::from_str(&raw)
        .with_context(|| format!("parsing packet spec YAML at {}", path.display()))?;
    Ok(spec)
}
