use std::path::Path;

use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct PackageInfo {
    pub pkgname: String,
    pub pkgver: String,
    pub pkgrel: String,
    pub epoch: Option<u64>,
    pub arch: String,
    pub desc: String,
    pub url: String,
    pub depends: Vec<String>,
    pub links: Vec<(String, String)>,
    pub install: Option<String>,
}

pub fn render(info: &PackageInfo) -> Result<String> {
    let mut out = String::new();

    out.push_str(&format!("pkgname={}\n", quote(&info.pkgname)));
    out.push_str(&format!("pkgver={}\n", quote(&info.pkgver)));
    out.push_str(&format!("pkgrel={}\n", info.pkgrel));
    if let Some(epoch) = info.epoch {
        out.push_str(&format!("epoch={epoch}\n"));
    }
    out.push_str(&format!("pkgdesc={}\n", quote(&info.desc)));
    out.push_str(&format!("arch=({})\n", quote(&info.arch)));
    out.push_str(&format!("url={}\n", quote(&info.url)));
    out.push_str("license=('custom')\n");
    out.push_str("options=(!strip !debug)\n");

    if info.depends.is_empty() {
        out.push_str("depends=()\n");
    } else {
        let deps = info
            .depends
            .iter()
            .map(|d| quote(d))
            .collect::<Vec<_>>()
            .join(" ");
        out.push_str(&format!("depends=({deps})\n"));
    }

    if let Some(install) = &info.install {
        out.push_str(&format!("install={}\n", quote(install)));
    }

    out.push_str("source=()\n");
    out.push_str("sha256sums=()\n\n");

    out.push_str("package() {\n");
    out.push_str("  cp -a \"$startdir/data/.\" \"$pkgdir/\"\n");

    for (src, dst) in &info.links {
        if !dst.starts_with('/') {
            bail!("链接目标必须是绝对路径: {dst}");
        }
        let parent = Path::new(dst)
            .parent()
            .unwrap_or_else(|| Path::new("/"));
        out.push_str(&format!(
            "  install -dm755 \"$pkgdir{}\"\n",
            parent.display()
        ));
        out.push_str(&format!(
            "  ln -sf {} \"$pkgdir{}\"\n",
            quote(src),
            dst
        ));
    }

    out.push_str("}\n");
    Ok(out)
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
