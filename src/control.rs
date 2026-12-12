use std::collections::BTreeMap;

use anyhow::{bail, Result};

#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct Control {
    pub package: String,
    pub version: String,
    pub architecture: String,
    pub depends: Vec<String>,
    pub pre_depends: Vec<String>,
    pub recommends: Vec<String>,
    pub provides: Vec<String>,
    pub conflicts: Vec<String>,
    pub replaces: Vec<String>,
    pub description: String,
    pub homepage: String,
    pub maintainer: String,
    pub installed_size: Option<u64>,
}

pub fn parse_control(text: &str) -> Result<Control> {
    let fields = parse_fields(text)?;

    let package = fields
        .get("package")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("control 缺少 Package 字段"))?;
    let version = fields
        .get("version")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("control 缺少 Version 字段"))?;
    let architecture = fields
        .get("architecture")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("control 缺少 Architecture 字段"))?;

    let description = fields
        .get("description")
        .and_then(|d| {
            d.lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_default();

    Ok(Control {
        package,
        version,
        architecture,
        depends: split_list(fields.get("depends")),
        pre_depends: split_list(fields.get("pre-depends")),
        recommends: split_list(fields.get("recommends")),
        provides: split_list(fields.get("provides")),
        conflicts: split_list(fields.get("conflicts")),
        replaces: split_list(fields.get("replaces")),
        description,
        homepage: fields.get("homepage").cloned().unwrap_or_default(),
        maintainer: fields.get("maintainer").cloned().unwrap_or_default(),
        installed_size: fields
            .get("installed-size")
            .and_then(|s| s.trim().parse::<u64>().ok()),
    })
}

fn split_list(value: Option<&String>) -> Vec<String> {
    value
        .map(|v| {
            v.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_fields(text: &str) -> Result<BTreeMap<String, String>> {
    let mut fields = BTreeMap::new();
    let mut current: Option<String> = None;

    for line in text.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(key) = &current {
                let entry = fields.entry(key.clone()).or_insert_with(String::new);
                entry.push('\n');
                entry.push_str(line.trim_start());
            }
            continue;
        }

        if line.trim().is_empty() {
            current = None;
            continue;
        }

        let Some((key, value)) = line.split_once(':') else {
            bail!("control 行无法解析: {line}");
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        fields.insert(key.clone(), value);
        current = Some(key);
    }

    if fields.is_empty() {
        bail!("control 为空");
    }
    Ok(fields)
}
