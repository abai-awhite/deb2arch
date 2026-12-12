use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct PkgVersion {
    pub epoch: Option<u64>,
    pub pkgver: String,
    pub pkgrel: String,
}

pub fn normalize(debian_version: &str) -> Result<PkgVersion> {
    let raw = debian_version.trim();
    if raw.is_empty() {
        bail!("Version 字段为空");
    }

    // Debian: [epoch:]upstream[-revision]
    let (epoch, rest) = match raw.split_once(':') {
        Some((e, rest)) if e.chars().all(|c| c.is_ascii_digit()) => {
            let epoch = e
                .parse::<u64>()
                .map_err(|_| anyhow::anyhow!("无法解析 epoch: {e}"))?;
            (if epoch == 0 { None } else { Some(epoch) }, rest)
        }
        _ => (None, raw),
    };

    let (upstream, revision) = match rest.rsplit_once('-') {
        Some((u, r)) => (u, r),
        None => (rest, ""),
    };

    let mut pkgver = upstream.to_string();
    let pkgrel = if revision.is_empty() {
        "1".to_string()
    } else if revision.chars().all(|c| c.is_ascii_digit()) {
        revision.to_string()
    } else {
        // Non-numeric Debian revision cannot be a pacman pkgrel.
        // Fold it into pkgver and keep pkgrel=1, warning about ordering.
        eprintln!(
            "warning: Debian revision '{revision}' 不是纯数字，已并入 pkgver；版本比较语义可能不同"
        );
        pkgver.push('.');
        pkgver.push_str(revision);
        "1".to_string()
    };

    if pkgver.contains('~') {
        eprintln!(
            "warning: pkgver 含 Debian 的 '~'（Arch vercmp 不支持该语义），已替换为 '_'"
        );
        pkgver = pkgver.replace('~', "_");
    }

    pkgver = sanitize(&pkgver);
    if pkgver.is_empty() {
        bail!("Version 清洗后为空: {debian_version}");
    }

    Ok(PkgVersion {
        epoch,
        pkgver,
        pkgrel,
    })
}

fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+') {
                c
            } else {
                '.'
            }
        })
        .collect::<String>()
        .trim_matches('.')
        .to_string()
}

pub fn map_arch(debian_arch: &str) -> Result<String> {
    let arch = match debian_arch.trim() {
        "amd64" | "x86_64" => "x86_64",
        "arm64" | "aarch64" => "aarch64",
        "armhf" => "armv7h",
        "armel" => "armv6h",
        "i386" | "i686" => "i686",
        "all" | "any" => "any",
        other => bail!("不支持的 Debian 架构: {other}"),
    };
    Ok(arch.to_string())
}

pub fn host_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x86_64",
        "aarch64" => "aarch64",
        "arm" => "armv7h",
        "x86" => "i686",
        other => other,
    }
}
