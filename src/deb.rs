use std::collections::BTreeMap;
use std::fs;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Component, Path};

use anyhow::{bail, Context, Result};

use crate::control::{self, Control};

#[derive(Debug)]
pub struct DebContents {
    pub control: Control,
    pub scripts: BTreeMap<String, String>,
}

pub fn read_deb(path: &Path, data_dest: Option<&Path>) -> Result<DebContents> {
    let file = File::open(path)
        .with_context(|| format!("无法打开 {}", path.display()))?;
    let mut archive = ar::Archive::new(BufReader::new(file));

    let mut control_raw: Option<String> = None;
    let mut scripts = BTreeMap::new();
    let mut saw_data = false;

    while let Some(next) = archive.next_entry() {
        let entry = next.context("读取 ar 条目失败")?;
        let raw_name = entry.header().identifier();
        let name = String::from_utf8_lossy(raw_name)
            .trim_end_matches(|c| c == '/' || c == '\0' || c == ' ')
            .to_string();

        if name.starts_with("control.tar") {
            let (control_text, control_scripts) = read_control_tar(&name, entry)
                .with_context(|| format!("解析 {name} 失败"))?;
            control_raw = Some(control_text);
            scripts = control_scripts;
        } else if name.starts_with("data.tar") {
            saw_data = true;
            if let Some(dest) = data_dest {
                extract_data_tar(&name, entry, dest)
                    .with_context(|| format!("解包 {name} 失败"))?;
            }
        }
    }

    if data_dest.is_some() && !saw_data {
        bail!("deb 中没有 data.tar.*");
    }

    let control_raw = control_raw
        .ok_or_else(|| anyhow::anyhow!("deb 中没有 control.tar.*"))?;
    let control = control::parse_control(&control_raw)?;

    Ok(DebContents { control, scripts })
}

fn read_control_tar<R: Read>(
    name: &str,
    reader: R,
) -> Result<(String, BTreeMap<String, String>)> {
    match compression(name) {
        "xz" => parse_control_tar(xz2::read::XzDecoder::new(reader)),
        "gz" => parse_control_tar(flate2::read::GzDecoder::new(reader)),
        "zst" => parse_control_tar(zstd::stream::read::Decoder::new(reader)?),
        "bz2" => parse_control_tar(bzip2::read::BzDecoder::new(reader)),
        "none" => parse_control_tar(reader),
        other => bail!("不支持的 control 压缩格式: {other}"),
    }
}

fn extract_data_tar<R: Read>(name: &str, reader: R, dest: &Path) -> Result<()> {
    match compression(name) {
        "xz" => unpack_tar(xz2::read::XzDecoder::new(reader), dest),
        "gz" => unpack_tar(flate2::read::GzDecoder::new(reader), dest),
        "zst" => unpack_tar(zstd::stream::read::Decoder::new(reader)?, dest),
        "bz2" => unpack_tar(bzip2::read::BzDecoder::new(reader), dest),
        "none" => unpack_tar(reader, dest),
        other => bail!("不支持的 data 压缩格式: {other}"),
    }
}

fn parse_control_tar<R: Read>(reader: R) -> Result<(String, BTreeMap<String, String>)> {
    let mut archive = tar::Archive::new(reader);
    let mut control: Option<String> = None;
    let mut scripts = BTreeMap::new();

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().to_string();
        let name = path
            .rsplit('/')
            .next()
            .unwrap_or(&path)
            .trim_start_matches("./")
            .to_string();

        if !matches!(
            name.as_str(),
            "control" | "preinst" | "postinst" | "prerm" | "postrm"
        ) {
            continue;
        }

        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .with_context(|| format!("读取 control.tar 内的 {name} 失败"))?;

        if name == "control" {
            control = Some(text);
        } else {
            scripts.insert(name, text);
        }
    }

    let control = control.ok_or_else(|| anyhow::anyhow!("control.tar 中没有 control 文件"))?;
    Ok((control, scripts))
}

fn unpack_tar<R: Read>(reader: R, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)
        .with_context(|| format!("创建目录 {} 失败", dest.display()))?;

    let mut archive = tar::Archive::new(reader);
    archive.set_preserve_permissions(true);
    archive.set_preserve_mtime(true);

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_path_buf();

        if path.as_os_str().is_empty() || path.as_os_str() == "." {
            continue;
        }
        if path.is_absolute()
            || path
                .components()
                .any(|c| matches!(c, Component::ParentDir))
        {
            bail!("拒绝不安全的路径: {}", path.display());
        }

        let ok = entry
            .unpack_in(dest)
            .with_context(|| format!("解包 {} 失败", path.display()))?;
        if !ok {
            bail!("拒绝越界路径: {}", path.display());
        }
    }

    Ok(())
}

fn compression(name: &str) -> &'static str {
    if name.ends_with(".xz") {
        "xz"
    } else if name.ends_with(".gz") {
        "gz"
    } else if name.ends_with(".zst") {
        "zst"
    } else if name.ends_with(".bz2") {
        "bz2"
    } else {
        "none"
    }
}
