//! Acquires OR-Tools, compiles the C ABI bridge, and emits link directives.
//!
//! `ORTOOLS_ROOT` names an existing install. Otherwise the features choose:
//! `build-libortools` builds from source, and `download-libortools` (default)
//! downloads the release. Features are additive, so the explicit choice wins
//! over the default.
//!
//! OR-Tools is linked statically, so an executable runs without its libraries.

mod artifacts;
mod fetch;
mod source;

use std::env;
use std::ffi::OsStr;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};

enum Mode {
    Download,
    Build,
    Root(PathBuf),
}

enum Toolchain {
    Msvc,
    Gnu,
}

/// Files the build reads from an OR-Tools install. The CMake file lives in the
/// library directory, which is `lib64` in the AlmaLinux archive.
const HEADER: &str = "include/ortools/sat/swig_helper.h";
const CMAKE_TARGETS: &str = "cmake/ortools/ortoolsTargets.cmake";
const LIB_DIRS: [&str; 2] = ["lib", "lib64"];

fn main() -> Result<()> {
    for path in ["build", "bridge"] {
        println!("cargo::rerun-if-changed={path}");
    }
    // The default cache directory comes from the platform variables.
    for var in [
        "ORTOOLS_ROOT",
        "CPSAT_CACHE_DIR",
        "DOCS_RS",
        "LOCALAPPDATA",
        "XDG_CACHE_HOME",
        "HOME",
    ] {
        println!("cargo::rerun-if-env-changed={var}");
    }
    // docs.rs builds without network, and rustdoc never links.
    if env::var_os("DOCS_RS").is_some() {
        return Ok(());
    }

    let target = env::var("TARGET")?;
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let toolchain = toolchain(&target)?;
    let root = match mode()? {
        Mode::Download => {
            let archive = artifacts::prebuilt(&target).with_context(|| {
                format!(
                    "no prebuilt OR-Tools for {target}; enable the build-libortools \
                     feature or set ORTOOLS_ROOT"
                )
            })?;
            fetch::extracted(archive, &fetch::cache_dir()?)?
        }
        Mode::Build => source::build(&fetch::cache_dir()?, &target)?,
        Mode::Root(root) => {
            println!("cargo::rerun-if-changed={}", root.join(HEADER).display());
            root
        }
    };
    ensure!(
        root.join(HEADER).exists(),
        "{} is not an OR-Tools C++ install",
        root.display()
    );
    let lib = LIB_DIRS
        .iter()
        .map(|dir| root.join(dir))
        .find(|lib| lib.join(CMAKE_TARGETS).exists())
        .with_context(|| {
            format!(
                "no lib/{CMAKE_TARGETS} or lib64/{CMAKE_TARGETS} in {}",
                root.display()
            )
        })?;
    let targets = lib.join(CMAKE_TARGETS);
    println!("cargo::rerun-if-changed={}", targets.display());
    let targets = fs::read_to_string(&targets)
        .with_context(|| format!("failed to read {}", targets.display()))?;
    ensure!(
        targets.contains("add_library(ortools::ortools STATIC IMPORTED"),
        "{} holds shared OR-Tools libraries, but cpsat-sys links static ones",
        root.display()
    );

    compile_bridge(&root, &targets, &toolchain)?;
    println!("cargo::rustc-link-search=native={}", lib.display());
    match toolchain {
        Toolchain::Msvc => link_msvc(&lib)?,
        Toolchain::Gnu => link_gnu(&lib, &out)?,
    }

    // Dependents read this as DEP_ORTOOLS_ROOT, for example to ship the
    // license notices.
    println!("cargo::metadata=root={}", root.display());
    Ok(())
}

fn mode() -> Result<Mode> {
    if let Some(path) = absolute_path_var("ORTOOLS_ROOT")? {
        return Ok(Mode::Root(path));
    }
    if env::var_os("CARGO_FEATURE_BUILD_LIBORTOOLS").is_some() {
        return Ok(Mode::Build);
    }
    if env::var_os("CARGO_FEATURE_DOWNLOAD_LIBORTOOLS").is_some() {
        return Ok(Mode::Download);
    }
    bail!("no OR-Tools source; enable download-libortools or build-libortools, or set ORTOOLS_ROOT")
}

/// Reads a path variable. The build script runs in the package directory, so a
/// relative path would not mean what the user typed.
fn absolute_path_var(var: &str) -> Result<Option<PathBuf>> {
    let Some(path) = env::var_os(var).map(PathBuf::from) else {
        return Ok(None);
    };
    ensure!(
        path.is_absolute(),
        "{var} must be absolute: {}",
        path.display()
    );
    Ok(Some(path))
}

fn toolchain(target: &str) -> Result<Toolchain> {
    if target.ends_with("-windows-msvc") {
        Ok(Toolchain::Msvc)
    } else if target.contains("-linux-gnu") {
        Ok(Toolchain::Gnu)
    } else {
        bail!("unsupported target {target}; expected *-windows-msvc or *-linux-gnu")
    }
}

fn compile_bridge(root: &Path, targets: &str, toolchain: &Toolchain) -> Result<()> {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        // link_gnu adds it after the archives, which need it too.
        .cpp_link_stdlib(None)
        .file("bridge/bridge.cc")
        .include("bridge")
        .include(root.join("include"));
    // Match the definitions OR-Tools exports to its CMake consumers, because
    // some of them change declarations in the installed headers.
    for define in exported_definitions(targets)? {
        match define.split_once('=') {
            Some((name, value)) => build.define(name, value),
            None => build.define(&define, None),
        };
    }
    // The rest mirror the exported compile options.
    match toolchain {
        Toolchain::Msvc => {
            build
                .std("c++20")
                .flags(["/Zc:preprocessor", "/Zc:__cplusplus", "/bigobj", "/utf-8"])
                .define("NOMINMAX", None)
                .define("WIN32_LEAN_AND_MEAN", "1");
        }
        Toolchain::Gnu => {
            build.std("c++17").flag("-fwrapv");
        }
    }
    build.compile("cpsat_bridge");
    Ok(())
}

/// Reads `INTERFACE_COMPILE_DEFINITIONS` of `ortools::ortools` from the
/// installed CMake package.
fn exported_definitions(targets: &str) -> Result<Vec<String>> {
    let block = targets
        .split("set_target_properties(ortools::ortools PROPERTIES")
        .nth(1)
        .and_then(|rest| rest.split("\n)").next())
        .with_context(|| format!("no ortools::ortools target in {CMAKE_TARGETS}"))?;
    let definitions = block
        .lines()
        .find_map(|line| line.trim().strip_prefix("INTERFACE_COMPILE_DEFINITIONS "))
        .with_context(|| format!("no compile definitions in {CMAKE_TARGETS}"))?;
    // The pinned archives export no generator expressions here. Dropping one
    // that a future version adds could change the bridge's ABI silently.
    ensure!(
        !definitions.contains("$<"),
        "generator expression in the compile definitions of {CMAKE_TARGETS}"
    );
    Ok(definitions
        .trim_matches('"')
        .split(';')
        .filter(|define| !define.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Links every archive of the install, because the linker takes only the
/// objects it needs. `-bundle` keeps a copy of them out of each `rlib`.
fn link_msvc(lib: &Path) -> Result<()> {
    for archive in archives(lib, "lib")? {
        if let Some(name) = archive.file_stem().and_then(OsStr::to_str) {
            println!("cargo::rustc-link-lib=static:-bundle={name}");
        }
    }
    for system in ["advapi32", "bcrypt", "dbghelp", "psapi", "ws2_32"] {
        println!("cargo::rustc-link-lib=dylib={system}");
    }
    Ok(())
}

/// Links every archive through a linker script, because GNU ld searches an
/// archive once unless a `GROUP` holds it, and a library cannot pass
/// `--start-group` to the executable that links it.
fn link_gnu(lib: &Path, out: &Path) -> Result<()> {
    let mut script = String::from("GROUP(\n");
    for archive in archives(lib, "a")? {
        writeln!(script, "\"{}\"", archive.display())?;
    }
    script.push_str(")\n");
    fs::write(out.join("libortools_group.a"), script)?;
    println!("cargo::rustc-link-search=native={}", out.display());
    println!("cargo::rustc-link-lib=static:-bundle=ortools_group");
    // These follow the archives, because GCC toolsets for older systems keep
    // part of stdc++ in an archive too.
    for system in ["stdc++", "m", "dl", "pthread", "rt"] {
        println!("cargo::rustc-link-lib=dylib={system}");
    }
    Ok(())
}

fn archives(lib: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let mut archives = Vec::new();
    for entry in fs::read_dir(lib)? {
        let path = entry?.path();
        if path.extension().is_some_and(|found| found == extension) {
            archives.push(path);
        }
    }
    archives.sort();
    Ok(archives)
}
