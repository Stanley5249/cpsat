//! Pinned OR-Tools archives.
//!
//! To bump the version, update `SOURCE` and take its SHA-256 from a real
//! download, for example `curl -fsSL <url> | sha256sum`. Then release new
//! static archives as docs/maintenance.md describes. Keep the vendored protos
//! in `crates/cpsat/proto` on the same tag.

pub struct Archive {
    pub url: &'static str,
    pub sha256: &'static str,
}

pub const SOURCE: Archive = Archive {
    url: "https://github.com/google/or-tools/archive/refs/tags/v9.15.tar.gz",
    sha256: "6395a00a97ff30af878ee8d7fd5ad0ab1c7844f7219182c6d71acbee1b5f3026",
};

// The source workflow builds both archives, because OR-Tools releases only
// shared libraries.
const WINDOWS: Archive = Archive {
    url: "https://github.com/Stanley5249/cpsat/releases/download/ortools-9.15/ortools-x86_64-pc-windows-msvc.tar.gz",
    sha256: "24e5361a04d3ebc9d8b1de43d37ee673701c80fda315ef4f4c0df9f043698ad8",
};

// The AlmaLinux 8 build needs only glibc 2.28 and the GCC 11 libstdc++, and
// both stay backward compatible, so it serves every newer distribution.
const LINUX: Archive = Archive {
    url: "https://github.com/Stanley5249/cpsat/releases/download/ortools-9.15/ortools-x86_64-unknown-linux-gnu.tar.gz",
    sha256: "e2c1e3e63fd2191cceb97edf4ea6a1772d2d04808e8c9e199eb9858c12ed6f49",
};

pub fn prebuilt(target: &str) -> Option<&'static Archive> {
    match target {
        "x86_64-pc-windows-msvc" => Some(&WINDOWS),
        "x86_64-unknown-linux-gnu" => Some(&LINUX),
        _ => None,
    }
}
