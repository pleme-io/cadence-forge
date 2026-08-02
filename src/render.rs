//! Markdown packet renderer.

use anyhow::{Context, Result};
use chrono::Utc;
use std::path::Path;

use crate::spec::{PacketSpec, Section, Source};

pub fn render(spec: &PacketSpec, spec_path: &Path) -> Result<String> {
    let mut out = String::new();

    // Header
    out.push_str(&format!("# {}\n\n", spec.title));
    if let Some(audience) = &spec.audience {
        out.push_str(&format!("**Audience:** {audience}\n"));
    }
    if let Some(cadence) = &spec.cadence {
        out.push_str(&format!("**Cadence:** {cadence}\n"));
    }
    out.push_str(&format!(
        "**Generated:** {}\n\n",
        Utc::now().format("%Y-%m-%d %H:%M UTC")
    ));
    out.push_str("---\n\n");

    // Section TOC
    if !spec.sections.is_empty() {
        out.push_str("**Contents**\n\n");
        for (i, s) in spec.sections.iter().enumerate() {
            out.push_str(&format!("{}. {}\n", i + 1, s.heading));
        }
        out.push('\n');
        out.push_str("---\n\n");
    }

    // Sections
    let parent = spec_path.parent().unwrap_or_else(|| Path::new("."));
    for s in &spec.sections {
        render_section(&mut out, s, parent)?;
        out.push_str("\n");
    }

    Ok(out)
}

fn render_section(out: &mut String, section: &Section, parent: &Path) -> Result<()> {
    out.push_str(&format!("## {}\n\n", section.heading));
    if let Some(desc) = &section.description {
        out.push_str(&format!("{desc}\n\n"));
    }
    match &section.source {
        Source::Inline { text } => {
            out.push_str(text);
            if !text.ends_with('\n') {
                out.push('\n');
            }
        }
        Source::File { path } => {
            let resolved = resolve(parent, path);
            let body = std::fs::read_to_string(&resolved)
                .with_context(|| format!("reading section file {}", resolved.display()))?;
            out.push_str(&body);
            if !body.ends_with('\n') {
                out.push('\n');
            }
        }
        Source::JsonFile { path } => {
            let resolved = resolve(parent, path);
            let body = std::fs::read_to_string(&resolved)
                .with_context(|| format!("reading json file {}", resolved.display()))?;
            out.push_str("```json\n");
            out.push_str(body.trim_end_matches('\n'));
            out.push_str("\n```\n");
        }
        Source::ForgeOutput { path, tool } => {
            let resolved = resolve(parent, path);
            let body = std::fs::read_to_string(&resolved)
                .with_context(|| format!("reading forge-output {}", resolved.display()))?;
            out.push_str(&format!("_Source: `{tool}`_\n\n"));
            out.push_str("```\n");
            out.push_str(body.trim_end_matches('\n'));
            out.push_str("\n```\n");
        }
    }
    Ok(())
}

fn resolve(parent: &Path, p: &Path) -> std::path::PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        parent.join(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{PacketSpec, Section};
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn renders_inline_section() {
        let spec = PacketSpec {
            id: "x".into(),
            title: "My Packet".into(),
            audience: Some("engineering".into()),
            cadence: Some("weekly".into()),
            sections: vec![Section {
                id: "summary".into(),
                heading: "Summary".into(),
                description: Some("Quick summary.".into()),
                source: Source::Inline {
                    text: "Body content.\n".into(),
                },
            }],
        };
        let out = render(&spec, Path::new(".")).unwrap();
        assert!(out.contains("# My Packet"));
        assert!(out.contains("**Audience:** engineering"));
        assert!(out.contains("## Summary"));
        assert!(out.contains("Quick summary."));
        assert!(out.contains("Body content."));
        assert!(out.contains("1. Summary"));
    }

    #[test]
    fn renders_file_section() {
        let tmp = TempDir::new().unwrap();
        let body_path = tmp.path().join("body.md");
        fs::write(&body_path, "# Inline\n\nSome **bold**.").unwrap();
        let spec = PacketSpec {
            id: "x".into(),
            title: "P".into(),
            audience: None,
            cadence: None,
            sections: vec![Section {
                id: "s".into(),
                heading: "S".into(),
                description: None,
                source: Source::File {
                    path: "body.md".into(),
                },
            }],
        };
        let spec_path = tmp.path().join("packet.yaml"); // for parent dir resolution
        std::fs::write(&spec_path, "dummy").unwrap();
        let out = render(&spec, &spec_path).unwrap();
        assert!(out.contains("Some **bold**."));
    }

    #[test]
    fn renders_forge_output_section() {
        let tmp = TempDir::new().unwrap();
        fs::write(
            tmp.path().join("trend.txt"),
            "cost_center-by-period trend\n  cc-a   $100  +10%",
        )
        .unwrap();
        let spec = PacketSpec {
            id: "x".into(),
            title: "P".into(),
            audience: None,
            cadence: None,
            sections: vec![Section {
                id: "trend".into(),
                heading: "Cost-center trend".into(),
                description: None,
                source: Source::ForgeOutput {
                    path: "trend.txt".into(),
                    tool: "showback-forge trend".into(),
                },
            }],
        };
        let spec_path = tmp.path().join("packet.yaml");
        std::fs::write(&spec_path, "dummy").unwrap();
        let out = render(&spec, &spec_path).unwrap();
        assert!(out.contains("_Source: `showback-forge trend`_"));
        assert!(out.contains("cc-a"));
        assert!(out.contains("```"));
    }

    #[test]
    fn renders_json_section_in_code_block() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("r.json"), "{\"key\": 1}").unwrap();
        let spec = PacketSpec {
            id: "x".into(),
            title: "P".into(),
            audience: None,
            cadence: None,
            sections: vec![Section {
                id: "j".into(),
                heading: "JSON".into(),
                description: None,
                source: Source::JsonFile {
                    path: "r.json".into(),
                },
            }],
        };
        let spec_path = tmp.path().join("packet.yaml");
        std::fs::write(&spec_path, "dummy").unwrap();
        let out = render(&spec, &spec_path).unwrap();
        assert!(out.contains("```json"));
        assert!(out.contains("{\"key\": 1}"));
    }
}
