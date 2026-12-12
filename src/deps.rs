use std::collections::{BTreeMap, BTreeSet};

/// Debian -> Arch dependency name mapping for common runtime libraries.
/// This intentionally stays explicit instead of guessing: an unmapped
/// dependency is reported and skipped rather than adding a package name
/// that does not exist on Arch.
const MAP: &[(&str, &str)] = &[
    ("libgtk-3-0", "gtk3"),
    ("libnotify4", "libnotify"),
    ("libnss3", "nss"),
    ("libnspr4", "nspr"),
    ("libxss1", "libxss"),
    ("libxtst6", "libxtst"),
    ("xdg-utils", "xdg-utils"),
    ("libatspi2.0-0", "at-spi2-core"),
    ("libatk1.0-0", "atk"),
    ("libatk-bridge2.0-0", "at-spi2-core"),
    ("libuuid1", "util-linux"),
    ("libsecret-1-0", "libsecret"),
    ("libappindicator3-1", "libayatana-appindicator"),
    ("libayatana-appindicator3-1", "libayatana-appindicator"),
    ("imagemagick", "imagemagick"),
    ("libasound2", "alsa-lib"),
    ("libasound2t64", "alsa-lib"),
    ("libgbm1", "mesa"),
    ("libdrm2", "libdrm"),
    ("libxkbcommon0", "libxkbcommon"),
    ("libxcomposite1", "libxcomposite"),
    ("libxdamage1", "libxdamage"),
    ("libxrandr2", "libxrandr"),
    ("libxinerama1", "libxinerama"),
    ("libxcursor1", "libxcursor"),
    ("libxi6", "libxi"),
    ("libxfixes3", "libxfixes"),
    ("libxrender1", "libxrender"),
    ("libxext6", "libxext"),
    ("libx11-6", "libx11"),
    ("libxcb1", "libxcb"),
    ("libsm6", "libsm"),
    ("libice6", "libice"),
    ("libcups2", "libcups"),
    ("libpango-1.0-0", "pango"),
    ("libpangocairo-1.0-0", "pango"),
    ("libcairo2", "cairo"),
    ("libgdk-pixbuf-2.0-0", "gdk-pixbuf2"),
    ("libglib2.0-0", "glib2"),
    ("libdbus-1-3", "dbus"),
    ("libexpat1", "expat"),
    ("libfontconfig1", "fontconfig"),
    ("libfreetype6", "freetype2"),
    ("libharfbuzz0b", "harfbuzz"),
    ("libpng16-16", "libpng"),
    ("libjpeg62-turbo", "libjpeg-turbo"),
    ("libtiff6", "libtiff"),
    ("libwebp7", "libwebp"),
    ("libxml2", "libxml2"),
    ("libxslt1.1", "libxslt"),
    ("libsqlite3-0", "sqlite"),
    ("libstdc++6", "gcc-libs"),
    ("libgcc-s1", "gcc-libs"),
    ("zlib1g", "zlib"),
    ("liblzma5", "xz"),
    ("libbz2-1.0", "bzip2"),
    ("libudev1", "systemd-libs"),
    ("libsystemd0", "systemd-libs"),
    ("libcap2", "libcap"),
    ("libpcre2-8-0", "pcre2"),
    ("libgl1", "libglvnd"),
    ("libegl1", "libglvnd"),
    ("libgles2", "libglvnd"),
    ("libvulkan1", "vulkan-icd-loader"),
    ("libopus0", "opus"),
    ("libvpx7", "libvpx"),
    ("libvpx9", "libvpx"),
    ("libgcrypt20", "libgcrypt"),
    ("libgpg-error0", "libgpg-error"),
    ("libgmp10", "gmp"),
    ("libnettle8", "nettle"),
    ("libhogweed6", "nettle"),
    ("libtasn1-6", "libtasn1"),
    ("libp11-kit0", "p11-kit"),
    ("libidn2-0", "libidn2"),
    ("libunistring2", "libunistring"),
    ("libpsl5", "libpsl"),
    ("libnghttp2-14", "libnghttp2"),
    ("libssh2-1", "libssh2"),
    ("librtmp1", "rtmpdump"),
    ("libcurl4", "curl"),
    ("libldap-2.5-0", "libldap"),
    ("libsasl2-2", "cyrus-sasl"),
    ("libkrb5-3", "krb5"),
    ("libk5crypto3", "krb5"),
    ("libcom-err2", "libcom_err"),
    ("libkeyutils1", "keyutils"),
    ("libcrypt1", "libxcrypt"),
    ("libselinux1", "libselinux"),
    ("libmount1", "util-linux"),
    ("libblkid1", "util-linux"),
    ("libfdisk1", "util-linux"),
    ("libsmartcols1", "util-linux"),
    ("libedit2", "libedit"),
    ("libbsd0", "libbsd"),
    ("libmd0", "libmd"),
    ("libgssapi-krb5-2", "krb5"),
    ("libtirpc3", "libtirpc"),
    ("libnsl2", "libnsl"),
    ("libacl1", "acl"),
    ("libattr1", "attr"),
    ("libaudit1", "audit"),
    ("libcap-ng0", "libcap-ng"),
    ("libseccomp2", "libseccomp"),
    ("liblz4-1", "lz4"),
    ("libzstd1", "zstd"),
    ("libbrotli1", "brotli"),
    ("libavahi-client3", "avahi"),
    ("libavahi-common3", "avahi"),
    ("libcairo-gobject2", "cairo"),
    ("libgraphite2-3", "graphite"),
    ("libthai0", "libthai"),
    ("libdatrie1", "libdatrie"),
    ("libfribidi0", "fribidi"),
    ("libepoxy0", "libepoxy"),
    ("libwayland-client0", "wayland"),
    ("libwayland-cursor0", "wayland"),
    ("libwayland-egl1", "wayland"),
    ("libxkbcommon-x11-0", "libxkbcommon-x11"),
    ("libxcb-render0", "libxcb"),
    ("libxcb-shm0", "libxcb"),
    ("libxcb-shape0", "libxcb"),
    ("libxcb-xfixes0", "libxcb"),
    ("libxcb-randr0", "libxcb"),
    ("libxcb-icccm4", "libxcb"),
    ("libxcb-image0", "libxcb"),
    ("libxcb-keysyms1", "libxcb"),
    ("libxcb-render-util0", "libxcb"),
    ("libxcb-util1", "libxcb"),
    ("libxcb-xkb1", "libxcb"),
    ("libxkbcommon0", "libxkbcommon"),
    ("libgtk-4-1", "gtk4"),
    ("libadwaita-1-0", "libadwaita"),
    ("libwebkit2gtk-4.1-0", "webkit2gtk-4.1"),
    ("libwebkit2gtk-4.0-37", "webkit2gtk"),
    ("libjavascriptcoregtk-4.1-0", "webkit2gtk-4.1"),
    ("libsoup-3.0-0", "libsoup3"),
    ("libsoup2.4-1", "libsoup"),
    ("libjson-glib-1.0-0", "json-glib"),
    ("libgstreamer1.0-0", "gstreamer"),
    ("libgstreamer-plugins-base1.0-0", "gst-plugins-base"),
    ("libgstpbutils-1.0-0", "gst-plugins-base"),
    ("libgstvideo-1.0-0", "gst-plugins-base"),
    ("libgstaudio-1.0-0", "gst-plugins-base"),
    ("libgstbase-1.0-0", "gstreamer"),
    ("libgobject-2.0-0", "glib2"),
    ("libgio-2.0-0", "glib2"),
    ("libgmodule-2.0-0", "glib2"),
];

pub fn parse_clause(clause: &str) -> Vec<String> {
    clause
        .split('|')
        .filter_map(|alt| {
            let alt = alt.trim();
            if alt.is_empty() || alt.starts_with("${") {
                return None;
            }
            let name = alt
                .split_whitespace()
                .next()
                .unwrap_or("")
                .split('(')
                .next()
                .unwrap_or("")
                .split(':')
                .next()
                .unwrap_or("")
                .trim();
            if name.is_empty() {
                None
            } else {
                Some(name.to_string())
            }
        })
        .collect()
}

pub fn map_name(name: &str, extra: &BTreeMap<String, String>) -> Option<String> {
    if let Some(mapped) = extra.get(name) {
        return Some(mapped.clone());
    }
    MAP.iter()
        .find(|(deb, _)| *deb == name)
        .map(|(_, arch)| (*arch).to_string())
}

/// Map a comma-separated Debian dependency list.
/// Returns (mapped dependencies, unmapped Debian names).
pub fn map_dep_list(
    clauses: &[String],
    extra: &BTreeMap<String, String>,
) -> (Vec<String>, Vec<String>) {
    let mut mapped = BTreeSet::new();
    let mut unknown = Vec::new();

    for clause in clauses {
        let alternatives = parse_clause(clause);
        if alternatives.is_empty() {
            continue;
        }

        let mut chosen = None;
        for alt in &alternatives {
            if let Some(name) = map_name(alt, extra) {
                chosen = Some(name);
                break;
            }
        }

        match chosen {
            Some(name) => {
                mapped.insert(name);
            }
            None => {
                unknown.push(alternatives.join(" | "));
            }
        }
    }

    let mut mapped: Vec<String> = mapped.into_iter().collect();
    mapped.sort();
    (mapped, unknown)
}
