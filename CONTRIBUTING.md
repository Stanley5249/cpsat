# Contributing

## Prerequisites

Follow the [build requirements](README.md#installation).

- Run project commands with [just](https://just.systems/man/en/packages.html).
- Formatting uses [Bun](https://bun.sh/docs/installation) for Oxfmt and [uv](https://docs.astral.sh/uv/getting-started/installation/) for Tombi.

Run `just` to list the recipes. Use `just fmt` to format changes, `just check` before a commit and `just ci` before a push or pull request.

## Changes

- Open an issue before adding public API or changing a [design decision](docs/design.md).
- Follow the [conventions](docs/conventions.md) for documentation, examples and tests. Update the [Python API comparison](docs/parity.md) when a mirrored method changes.
- Follow the [maintenance guide](docs/maintenance.md) for OR-Tools and Buffa upgrades or new targets. Only change vendored `.proto` files when upgrading OR-Tools.

## Generated files

Edit the source and regenerate the output with the matching recipe. Stage the changes, then run the corresponding check separately from `just ci`. Each check regenerates the files and compares them with the Git index.

| Source           | Regenerate          | Verify                | Extra tools                                                                            |
| ---------------- | ------------------- | --------------------- | -------------------------------------------------------------------------------------- |
| Protobuf schemas | `just gen-proto`    | `just check-proto`    | [Buf](https://buf.build/docs/cli/installation/)                                        |
| C bridge header  | `just gen-bindings` | `just check-bindings` | [bindgen-cli and libclang](https://rust-lang.github.io/rust-bindgen/requirements.html) |
| Python models    | `just gen-fixtures` | `just check-fixtures` | uv                                                                                     |

## Commits

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/).

```text
<type>[(<scope>)]: <description>

[body]
```

- Write the description as an imperative phrase. Aim for a subject under 50 characters, and keep it within 72.
- Add a body only when the subject leaves the reason unclear. Keep it to two short paragraphs or five bullets, with lines of 72 characters or fewer.
- Make one commit per action: a feature with its tests and docs, or a single fix, move, rename, refactor, reformat, or dependency update.

### Types

| Type       | Use for                                                      |
| ---------- | ------------------------------------------------------------ |
| `feat`     | New public API or behavior                                   |
| `fix`      | A bug fix                                                    |
| `perf`     | A faster or leaner path with the same behavior               |
| `refactor` | A code change with the same behavior, including renames      |
| `test`     | Tests and fixtures only                                      |
| `docs`     | Documents and doc comments only                              |
| `style`    | Formatting and rewrapping only, in code, docs, or manifests  |
| `build`    | Manifests, build configs, the build script, and the justfile |
| `ci`       | `.github/workflows`                                          |
| `chore`    | Lint, formatter, and editor configs, and anything else       |
| `revert`   | A revert of an earlier commit                                |

For build script changes, prefer `fix`, `perf` or `refactor` when they describe the change more precisely than `build`.

### Scopes

Use `cpsat` or `cpsat-sys` when a change affects one crate. Omit the scope for changes to both crates, repository files and CI.

### Breaking changes

Until the first crates.io release, change interfaces in place and leave out `!` and the `BREAKING CHANGE:` footer. After it, mark each breaking change with both.

### Examples

```text
feat(cpsat): add the circuit constraint
build(cpsat-sys): choose OR-Tools by features
docs: explain how to deploy the solver
```

## Branches

Name a branch `<type>/<topic>` with a short kebab-case topic, such as `feat/reservoir` or `fix/domain-union`.

## Issues and pull requests

- Write the title as a plain description of the problem or the change, such as "Add the reservoir constraint". Commit types and scopes are not needed.
- Keep the description short. Say what changes and why, and add only the context a reviewer needs, such as related issues or how you tested it.
- Apply the existing labels that fit, such as `bug`, `enhancement`, or `documentation`.

## License

Unless you state otherwise, any contribution you submit for inclusion, as defined in the Apache-2.0 license, is dual licensed as in the README, without additional terms or conditions.
