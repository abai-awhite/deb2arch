# deb2arch

把 Debian `.deb` 转换成 Arch Linux 的 `.pkg.tar.zst`，用 `pacman -U` 安装。

## 安装

从 [Releases](https://github.com/abai-awhite/deb2arch/releases) 下载对应架构的包。

Arch Linux：

```bash
sudo pacman -U deb2arch-0.1.0-1-x86_64.pkg.tar.zst
# ARM64: deb2arch-0.1.0-1-aarch64.pkg.tar.zst
```

Debian / Ubuntu（12+）：

```bash
sudo apt install ./deb2arch_0.1.0_amd64.deb
# ARM64: deb2arch_0.1.0_arm64.deb
```

校验下载文件：

```bash
sha256sum -c SHA256SUMS
```

也可以从源码安装：

```bash
cargo install --path .
```

## 特点

- 用 `bsdtar` 之外的纯 Rust 解包：`ar` + `tar` + `xz2`/`flate2`/`zstd`/`bzip2`
- 不手工拼 `.PKGINFO`，而是生成 PKGBUILD 交给 `makepkg`，包格式更可靠
- Debian 依赖名到 Arch 依赖名的显式映射；未知依赖会警告并跳过
- 默认不执行 Debian 维护者脚本；`--scripts` 才转成 pacman `.INSTALL`
- 支持 `amd64/arm64/armhf/i386/all` 架构映射
- 支持 Debian epoch、revision、`~` 的处理与警告
- 可选创建软链、直接安装

## 构建

```bash
cd ~/projects/deb2arch
cargo build --release
```

二进制在 `target/release/deb2arch`。

## 用法

```bash
# 只看元数据和依赖映射
deb2arch --dry-run package.deb

# 生成包到当前目录
deb2arch package.deb

# 生成到指定目录
deb2arch -o ~/Downloads package.deb

# 生成并安装
deb2arch --install package.deb

# 额外依赖映射
deb2arch --map libfoo1=foo package.deb

# 创建软链
deb2arch --link /opt/App/app:/usr/bin/app package.deb

# 把 Debian postinst/prerm 转成 .INSTALL
deb2arch --scripts package.deb
```

## 限制

- 不执行 Debian 的 `preinst/postinst/prerm/postrm`，除非显式 `--scripts`
- 不处理 `conffiles`、`alternatives`、`triggers`、debconf
- 复杂依赖（例如带 alternatives 或版本约束）可能需要 `--map`
- 仅支持与当前主机相同架构的包（`all` 除外）

## 输出

生成的包可以用：

```bash
pacman -Qip package.pkg.tar.zst
pacman -Qlp package.pkg.tar.zst
sudo pacman -U package.pkg.tar.zst
```

卸载：

```bash
sudo pacman -Rns <pkgname>
```
