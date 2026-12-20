//! Runtime loader for external private prompts (`prompts.toml`).
//!
//! Lookup order:
//! 1. `HZ_PROMPTS_FILE` environment variable (used by tests and custom installs)
//! 2. `%LOCALAPPDATA%\GiaLo\prompts.toml` (Windows) or `$XDG_DATA_HOME/gialo/prompts.toml` / `$HOME/.local/share/gialo/prompts.toml`
//!
//! Zero new dependencies: verifies SHA-256 via `sha2` and parses JSON-quoted TOML strings via `serde_json`.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PromptEntry {
    pub sha256: Option<String>,
    pub template: String,
}

#[derive(Debug, Clone)]
pub struct PromptPack {
    pub pack_sha256: Option<String>,
    pub entries: HashMap<String, PromptEntry>,
}

fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn default_prompts_path() -> Option<PathBuf> {
    if let Some(override_path) = std::env::var_os("HZ_PROMPTS_FILE") {
        let p = PathBuf::from(override_path);
        if !p.as_os_str().is_empty() {
            return Some(p);
        }
    }
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(local_app_data);
        if p.is_absolute() {
            return Some(p.join("GiaLo").join("prompts.toml"));
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        let p = PathBuf::from(xdg);
        if p.is_absolute() {
            return Some(p.join("gialo").join("prompts.toml"));
        }
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share").join("gialo").join("prompts.toml"))
}

fn parse_toml_string(val: &str) -> anyhow::Result<String> {
    let trimmed = val.trim();
    if trimmed.starts_with('"') {
        let s: String = serde_json::from_str(trimmed)
            .map_err(|e| anyhow::anyhow!("Invalid quoted prompt string: {e}"))?;
        Ok(s)
    } else {
        anyhow::bail!("Prompt string must be double-quoted")
    }
}

pub fn parse_prompts_toml(content: &str) -> anyhow::Result<PromptPack> {
    let mut pack_sha256: Option<String> = None;
    let mut entries: HashMap<String, PromptEntry> = HashMap::new();
    let mut current_section: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let sec = line[1..line.len() - 1].trim();
            if sec.is_empty() {
                anyhow::bail!("Empty TOML section header");
            }
            current_section = Some(sec.to_string());
            entries.entry(sec.to_string()).or_insert_with(|| PromptEntry {
                sha256: None,
                template: String::new(),
            });
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        match current_section.as_deref() {
            None => {
                if key == "pack_sha256" {
                    pack_sha256 = Some(parse_toml_string(v)?);
                }
            }
            Some(sec) => {
                let entry = entries.entry(sec.to_string()).or_insert_with(|| PromptEntry {
                    sha256: None,
                    template: String::new(),
                });
                match key {
                    "sha256" => entry.sha256 = Some(parse_toml_string(v)?),
                    "template" => entry.template = parse_toml_string(v)?,
                    _ => {}
                }
            }
        }
    }

    if entries.is_empty() {
        anyhow::bail!("Prompt pack is empty");
    }

    let mut digest_lines = Vec::with_capacity(entries.len());
    for (sec, entry) in &entries {
        if entry.template.is_empty() {
            anyhow::bail!("Prompt template '{sec}' is empty");
        }
        let actual = sha256_hex(&entry.template);
        if let Some(expected) = &entry.sha256 {
            if !expected.eq_ignore_ascii_case(&actual) {
                anyhow::bail!("SHA-256 mismatch for prompt '{sec}'");
            }
        }
        digest_lines.push(format!("{sec}:{actual}"));
    }
    digest_lines.sort();
    if let Some(expected_pack) = &pack_sha256 {
        let actual_pack = sha256_hex(&digest_lines.join("\n"));
        if !expected_pack.eq_ignore_ascii_case(&actual_pack) {
            anyhow::bail!("SHA-256 mismatch for prompt pack");
        }
    }

    Ok(PromptPack {
        pack_sha256,
        entries,
    })
}

pub fn load_prompt_pack() -> anyhow::Result<PromptPack> {
    let path = default_prompts_path()
        .ok_or_else(|| anyhow::anyhow!("Không xác định được đường dẫn prompts.toml"))?;
    let content = fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("Chưa tìm thấy tệp cấu hình prompt riêng ({}): {e}", path.display()))?;
    parse_prompts_toml(&content)
}

pub fn get_prompt(key: &str) -> anyhow::Result<String> {
    let pack = load_prompt_pack()?;
    pack.entries
        .get(key)
        .map(|e| e.template.clone())
        .ok_or_else(|| anyhow::anyhow!("Thiếu mẫu prompt '{key}' trong prompts.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_pack_and_rejects_bad_hash() {
        let h = sha256_hex("hello");
        let pack_h = sha256_hex(&format!("k1:{h}"));
        let ok = format!("pack_sha256 = \"{pack_h}\"\n[k1]\nsha256 = \"{h}\"\ntemplate = \"hello\"\n");
        let parsed = parse_prompts_toml(&ok).expect("valid pack");
        assert_eq!(parsed.entries["k1"].template, "hello");

        let bad = format!("pack_sha256 = \"{pack_h}\"\n[k1]\nsha256 = \"{h}\"\ntemplate = \"tampered\"\n");
        assert!(parse_prompts_toml(&bad).is_err());
    }

    #[test]
    fn missing_file_returns_error() {
        let content = fs::read_to_string("D:/UET_Master_Private_Vault/prompts/myzalo/v1/prompts.toml");
        if let Ok(raw) = content {
            let parsed = parse_prompts_toml(&raw).expect("vault prompts.toml valid");
            assert!(parsed.entries.contains_key("llm_system"));
            assert!(parsed.entries.contains_key("llm_summarize_instruction"));
            assert!(parsed.entries.contains_key("agent_system"));
            assert!(parsed.entries.contains_key("agent_data_header"));
        }
        let missing = parse_prompts_toml("");
        assert!(missing.is_err());
    }
}
