use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

pub fn run_makepkg(work: &Path, output_dir: &Path, pkgname: &str) -> Result<PathBuf> {
    let pkgout = work.join("pkgout");
    fs::create_dir_all(&pkgout)?;
    fs::create_dir_all(output_dir)
        .with_context(|| format!("创建输出目录 {} 失败", output_dir.display()))?;

    let status = Command::new("makepkg")
        .arg("-f")
        .arg("--noconfirm")
        .current_dir(work)
        .env("PKGDEST", &pkgout)
        .env("PKGEXT", ".pkg.tar.zst")
        .status()
        .context("无法运行 makepkg（需要 base-devel / fakeroot）")?;

    if !status.success() {
        bail!("makepkg 失败，请检查上面的输出");
    }

    let prefix = format!("{pkgname}-");
    let mut package = None;
    for entry in fs::read_dir(&pkgout)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(&prefix)
            && name.ends_with(".pkg.tar.zst")
            && !name.contains("-debug-")
        {
            package = Some(entry.path());
            break;
        }
    }

    let package =
        package.ok_or_else(|| anyhow::anyhow!("makepkg 没有生成 .pkg.tar.zst"))?;
    let dest = output_dir.join(
        package
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("包路径没有文件名"))?,
    );

    if dest.exists() {
        fs::remove_file(&dest)
            .with_context(|| format!("删除旧包 {} 失败", dest.display()))?;
    }

    match fs::rename(&package, &dest) {
        Ok(()) => {}
        Err(_) => {
            fs::copy(&package, &dest).with_context(|| {
                format!(
                    "复制 {} 到 {} 失败",
                    package.display(),
                    dest.display()
                )
            })?;
            fs::remove_file(&package).ok();
        }
    }

    Ok(dest)
}
