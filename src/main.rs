mod build;
mod control;
mod deb;
mod deps;
mod pkgbuild;
mod version;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "deb2arch",
    version,
    about = "Convert Debian .deb packages to Arch Linux pacman packages"
)]
struct Cli {
    /// Path to the .deb file
    deb: PathBuf,

    /// Output directory (default: current directory)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Only parse metadata and print it; do not build
    #[arg(long)]
    dry_run: bool,

    /// Install with pacman -U after building
    #[arg(long)]
    install: bool,

    /// Include Debian maintainer scripts as pacman .INSTALL
    #[arg(long)]
    scripts: bool,

    /// Add a Debian->Arch dependency mapping, e.g. libfoo1=foo
    #[arg(long = "map", value_name = "DEB=ARCH")]
    maps: Vec<String>,

    /// Add a symlink to the package, e.g. /opt/App/app:/usr/bin/app
    #[arg(long = "link", value_name = "SRC:DST")]
    links: Vec<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if unsafe { libc::geteuid() } == 0 {
        bail!("请用普通用户运行 deb2arch，不要用 root/sudo；makepkg 拒绝 root 构建");
    }

    let extra_maps = parse_maps(&cli.maps)?;
    let links = parse_links(&cli.links)?;

    if cli.dry_run {
        let contents = deb::read_deb(&cli.deb, None)?;
        let info = build_info(&contents, &extra_maps, &links, cli.scripts)?;
        print_info(&info);
        return Ok(());
    }

    let work_root = work_root()?;
    fs::create_dir_all(&work_root)
        .with_context(|| format!("创建缓存目录 {} 失败", work_root.display()))?;
    let work = tempfile::Builder::new()
        .prefix("work-")
        .tempdir_in(&work_root)
        .context("创建临时工作目录失败")?;
    let data_dir = work.path().join("data");
    fs::create_dir_all(&data_dir)?;

    eprintln!("==> 读取 {}", cli.deb.display());
    let contents = deb::read_deb(&cli.deb, Some(&data_dir))?;
    let info = build_info(&contents, &extra_maps, &links, cli.scripts)?;

    let pkgbuild = pkgbuild::render(&info)?;
    fs::write(work.path().join("PKGBUILD"), pkgbuild)
        .context("写入 PKGBUILD 失败")?;

    if cli.scripts {
        if let Some(install) = render_install_script(&contents.scripts) {
            fs::write(work.path().join("deb2arch.install"), install)
                .context("写入 .INSTALL 失败")?;
        }
    }

    eprintln!(
        "==> 构建 {} {}-{}",
        info.pkgname, info.pkgver, info.pkgrel
    );
    let output = match cli.output {
        Some(dir) => dir,
        None => env::current_dir().context("获取当前目录失败")?,
    };
    let package = build::run_makepkg(work.path(), &output, &info.pkgname)?;
    println!("{}", package.display());

    if cli.install {
        install_package(&package)?;
    }

    Ok(())
}

fn build_info(
    contents: &deb::DebContents,
    extra_maps: &BTreeMap<String, String>,
    links: &[(String, String)],
    include_scripts: bool,
) -> Result<pkgbuild::PackageInfo> {
    let control = &contents.control;
    let pkgver = version::normalize(&control.version)?;
    let arch = version::map_arch(&control.architecture)?;

    if arch != "any" && arch != version::host_arch() {
        bail!(
            "deb 架构为 {arch}，当前主机为 {}，暂不支持交叉构建",
            version::host_arch()
        );
    }

    let mut clauses = control.pre_depends.clone();
    clauses.extend(control.depends.clone());
    let (depends, unknown) = deps::map_dep_list(&clauses, extra_maps);

    for dep in &unknown {
        eprintln!("warning: 未映射的 Debian 依赖，已跳过: {dep}");
    }
    if !control.recommends.is_empty() {
        eprintln!(
            "note: Recommends（可选，未加入 depends）: {}",
            control.recommends.join(", ")
        );
    }

    let pkgname = sanitize_pkgname(&control.package)?;
    let desc = if control.description.trim().is_empty() {
        control.package.clone()
    } else {
        control.description.clone()
    };
    let url = if control.homepage.trim().is_empty() {
        "https://example.invalid".to_string()
    } else {
        control.homepage.clone()
    };
    let install = if include_scripts && !contents.scripts.is_empty() {
        Some("deb2arch.install".to_string())
    } else {
        None
    };

    Ok(pkgbuild::PackageInfo {
        pkgname,
        pkgver: pkgver.pkgver,
        pkgrel: pkgver.pkgrel,
        epoch: pkgver.epoch,
        arch,
        desc,
        url,
        depends,
        links: links.to_vec(),
        install,
    })
}

fn print_info(info: &pkgbuild::PackageInfo) {
    let epoch = info
        .epoch
        .map(|e| format!("{e}:"))
        .unwrap_or_default();
    println!("Package : {}", info.pkgname);
    println!("Version : {}{}-{}", epoch, info.pkgver, info.pkgrel);
    println!("Arch    : {}", info.arch);
    println!("Desc    : {}", info.desc);
    println!("URL     : {}", info.url);
    println!(
        "Depends : {}",
        if info.depends.is_empty() {
            "(none)".to_string()
        } else {
            info.depends.join(" ")
        }
    );
    if let Some(install) = &info.install {
        println!("Install : {install} (Debian maintainer scripts)");
    }
    if !info.links.is_empty() {
        let links = info
            .links
            .iter()
            .map(|(src, dst)| format!("{src} -> {dst}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!("Links   : {links}");
    }
}

fn parse_maps(values: &[String]) -> Result<BTreeMap<String, String>> {
    let mut maps = BTreeMap::new();
    for value in values {
        let Some((deb, arch)) = value.split_once('=') else {
            bail!("--map 需要 DEB=ARCH 格式: {value}");
        };
        if deb.trim().is_empty() || arch.trim().is_empty() {
            bail!("--map 两侧不能为空: {value}");
        }
        maps.insert(deb.trim().to_string(), arch.trim().to_string());
    }
    Ok(maps)
}

fn parse_links(values: &[String]) -> Result<Vec<(String, String)>> {
    let mut links = Vec::new();
    for value in values {
        let Some((src, dst)) = value.split_once(':') else {
            bail!("--link 需要 SRC:DST 格式: {value}");
        };
        if src.trim().is_empty() || dst.trim().is_empty() {
            bail!("--link 两侧不能为空: {value}");
        }
        if !dst.starts_with('/') {
            bail!("--link 目标必须是绝对路径: {value}");
        }
        links.push((src.trim().to_string(), dst.trim().to_string()));
    }
    Ok(links)
}

fn sanitize_pkgname(name: &str) -> Result<String> {
    let mut out: String = name
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '+' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();

    while out.starts_with('-') || out.starts_with('.') {
        out.remove(0);
    }
    while out.ends_with('-') || out.ends_with('.') {
        out.pop();
    }

    if out.is_empty() {
        bail!("Package 字段清洗后为空: {name}");
    }
    Ok(out)
}

fn work_root() -> Result<PathBuf> {
    let base = if let Some(cache) = env::var_os("XDG_CACHE_HOME") {
        PathBuf::from(cache)
    } else {
        let home = env::var_os("HOME")
            .ok_or_else(|| anyhow::anyhow!("HOME 未设置，无法确定缓存目录"))?;
        PathBuf::from(home).join(".cache")
    };
    Ok(base.join("deb2arch"))
}

fn render_install_script(scripts: &BTreeMap<String, String>) -> Option<String> {
    let mut out = String::new();

    if let Some(body) = scripts.get("preinst") {
        out.push_str(&wrap_script("pre_install", "install", body));
    }
    if let Some(body) = scripts.get("postinst") {
        out.push_str(&wrap_script("post_install", "configure", body));
        out.push_str(&wrap_script("post_upgrade", "configure", body));
    }
    if let Some(body) = scripts.get("prerm") {
        out.push_str(&wrap_script("pre_remove", "remove", body));
    }
    if let Some(body) = scripts.get("postrm") {
        out.push_str(&wrap_script("post_remove", "remove", body));
    }

    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn wrap_script(func: &str, arg: &str, body: &str) -> String {
    let body = body
        .lines()
        .filter(|line| !line.starts_with("#!"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{func}() {{\n  (\n    set -- {arg}\n{body}\n  )\n}}\n\n")
}

fn install_package(package: &Path) -> Result<()> {
    let status = Command::new("sudo")
        .arg("pacman")
        .arg("-U")
        .arg("--noconfirm")
        .arg(package)
        .status()
        .context("无法运行 sudo pacman")?;
    if !status.success() {
        bail!("pacman -U 失败");
    }
    Ok(())
}
