# Build and deployment

By default, `cpsat-sys` downloads OR-Tools and links it statically to your executable. You can also use an existing installation or build from source.

## Acquisition

The build script picks the first mode that applies:

```text
ORTOOLS_ROOT set?            --yes--> link that install
        | no
feature build-libortools?    --yes--> build from source with CMake
        | no
feature download-libortools? --yes--> download the pinned archive (default)
        | no
error
```

Set `ORTOOLS_ROOT` to the absolute path of the installation directory containing `include` and `lib`. CMake calls this directory `ortools_ROOT` when you use `find_package`. Windows ignores case in variable names, so there the two are one variable with one meaning.

## Offline builds

Set `CPSAT_CACHE_DIR` to an absolute path to share downloads and builds. The default is `%LOCALAPPDATA%\cpsat` on Windows. On Linux the build script uses `$XDG_CACHE_HOME/cpsat` or falls back to `~/.cache/cpsat` if `XDG_CACHE_HOME` is unset.

OR-Tools cannot be vendored inside the crate, as `openssl-src` or `rusqlite`'s `bundled` do. The source archive exceeds the 10 MB crates.io limit, and its CMake build fetches Abseil, Protobuf, and other dependencies during configure. The pinned URL and SHA-256 in `crates/cpsat-sys/build/artifacts.rs` stand in for a vendored copy.

To build without network, do one of these:

- Extract the archive that `artifacts.rs` pins for the target, and set `ORTOOLS_ROOT` to the directory inside it that holds `include` and `lib`.
- Copy a filled `CPSAT_CACHE_DIR` from a machine with network.

Deleting `CPSAT_CACHE_DIR` makes the next build download and extract again.

## Linking

An executable with shared OR-Tools libraries starts only through Cargo or with extra setup, such as an rpath on Linux or DLLs beside it on Windows. `cpsat-sys` avoids this by linking OR-Tools statically.

OR-Tools publishes only shared libraries, so the archives come from this repository's `source` workflow. Your toolchain must be at least as new as the one that built the archive:

| Target                     | Built with                                         |
| -------------------------- | -------------------------------------------------- |
| `x86_64-pc-windows-msvc`   | the latest MSVC 2022                               |
| `x86_64-unknown-linux-gnu` | GCC 11 and glibc 2.28, in an AlmaLinux 8 container |

Another crate that links Protobuf or Abseil statically into the same executable causes duplicate symbols.

The build script rejects an `ORTOOLS_ROOT` with shared libraries, which includes the official OR-Tools archives.

## Deployment

An executable needs only the license notices, which are in `share` under the OR-Tools directory. Your own build script can read that directory from `DEP_ORTOOLS_ROOT`. Cargo passes this variable only to packages that depend on `cpsat-sys` directly.

## Prior art

| Crate         | Download              | Build from source  | Existing install   |
| ------------- | --------------------- | ------------------ | ------------------ |
| `ort-sys`     | `download-binaries`   | none               | `ORT_LIB_LOCATION` |
| `torch-sys`   | `download-libtorch`   | none               | `LIBTORCH`         |
| `openssl-sys` | none                  | `vendored`         | `OPENSSL_DIR`      |
| `scip-sys`    | `bundled`             | `from-source`      | `SCIPOPTDIR`       |
| `highs-sys`   | none                  | `build` (default)  | `discover` feature |
| `cpsat-sys`   | `download-libortools` | `build-libortools` | `ORTOOLS_ROOT`     |

`download-libortools` follows `torch-sys`. `vendored` and `bundled` usually mean source shipped inside the crate, which does not fit here.
