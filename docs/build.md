# Build and deployment

By default, `cpsat-sys` downloads OR-Tools and links it to your executable, statically on Windows and dynamically on Linux. You can also use an existing installation or build from source.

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

Deleting `CPSAT_CACHE_DIR` makes the next build download and extract again. On Linux, `cargo run` and `cargo test` find the OR-Tools shared libraries while Cargo's `build.build-dir` stays inside the target directory, which is the default. The `cpsat-sys` build script explains why.

## Linking

Windows has no equivalent of an rpath, so an executable with OR-Tools DLLs starts only through Cargo or with the DLLs beside it. Otherwise, Windows shows a blocking dialog. `cpsat-sys` avoids this by linking OR-Tools statically there.

OR-Tools publishes only shared libraries, so the Windows archive comes from this repository's `source` workflow. Your linker must be at least as new as the compiler that built the archive, which is the latest MSVC 2022. Another crate that links Protobuf or Abseil statically into the same executable causes duplicate symbols.

Linux keeps the official shared libraries, because they need only glibc 2.28 and an rpath finds them.

The build script rejects an `ORTOOLS_ROOT` with the other kind of library.

## Deployment

A Windows executable needs only the license notices, which are in `share` under the OR-Tools directory. Your own build script can read that directory from `DEP_ORTOOLS_ROOT`.

A Linux executable also needs the shared libraries. Copy the contents of the `runtime` folder in the `cpsat-sys` build output next to it, which include the notices. Your own build script can read that folder from `DEP_ORTOOLS_RUNTIME`. Cargo passes both variables only to packages that depend on `cpsat-sys` directly.

The executable needs an `$ORIGIN` rpath, which a library cannot set for your binary, so add it to `.cargo/config.toml`:

```toml
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-Wl,-rpath,$ORIGIN"]
```

This repository's `.cargo/config.toml` does the same, and the CI `test` job runs `crates/cpsat/examples/solve.rs` from a directory that holds only the copied runtime. A `RUSTFLAGS` environment variable replaces these `rustflags`.

`cpsat-sys` leaves the target directory alone. `ort`'s `copy-dylibs` links libraries into `target/<profile>` by guessing that path from `OUT_DIR`, which writes outside `OUT_DIR` and breaks when `build.build-dir` moves.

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
