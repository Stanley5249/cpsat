# Maintenance

Checklists for the recurring upgrades. A step that names a CI check fails the build when it is missed.

## Bump OR-Tools

1. Update every URL and SHA-256 in `crates/cpsat-sys/build/artifacts.rs`, following its module comment. Update `SOURCE` first, then follow [Release the archives](#release-the-archives).
2. Copy `cp_model.proto` and `sat_parameters.proto` from the new tag into `crates/cpsat/proto/ortools/sat`, then run `just gen-proto`. CI compares the files with the tag.
3. Set the `ortools==` pin in the `gen-fixtures` recipe to the full version in the archive names, such as `9.15.6755`, then run `just gen-fixtures`. CI compares the pin with the tag.
4. Compare `OPTIONS` in `crates/cpsat-sys/build/source.rs` with the new root `CMakeLists.txt` defaults.
5. Recheck the facts section of `docs/design.md` and the reference links in `docs/parity.md`, and update the version in the build metadata example in `docs/roadmap.md`.
6. Search for the old version, such as `rg 9\.15`, to find test comments that cite Python's output, and rerun the samples they name.
7. Run `just ci`.

## Release the archives

Do this after a change to `SOURCE`, to the options in `crates/cpsat-sys/build/source.rs`, or to `static.cmake`.

1. Run the `source` workflow on the branch, then download its archives with `gh run download`.
2. Publish them under a new tag, such as `gh release create ortools-9.15 --latest=false ortools-*.tar.xz`. Never replace a published archive, because older commits pin its hash.
3. Set the URLs and SHA-256 of `WINDOWS` and `LINUX` in `artifacts.rs`.

## Bump Buffa

1. Set the same version for `buffa` in the root `Cargo.toml` and for the plugin in `crates/cpsat/proto/buf.gen.yaml`. CI compares the two.
2. Run `just gen-proto`, then `just ci`.
3. Read the Buffa changelog for changes to proto2 defaults, and update `docs/buffa-proto2-defaults.md`.

## Add a target

1. Add the target to the matrix in `.github/workflows/source.yml`, then follow [Release the archives](#release-the-archives).
2. Add the archive to `crates/cpsat-sys/build/artifacts.rs` and its `prebuilt` match.
3. Extend `toolchain` and add a link function in `crates/cpsat-sys/build/main.rs`.
4. Add the target to the `test` matrix in `.github/workflows/ci.yml` and to the supported targets in the README.
