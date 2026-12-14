# cpsat

Rust bindings for the Google OR-Tools CP-SAT solver.

If you use Python's `CpModel`, the [Python API comparison] maps its methods to Rust and explains where their behavior differs.

## Installation

Install [Rust](https://rustup.rs/) and a C++ compiler for your target. The build also runs `curl` and `tar`, which Windows 10 and most Linux distributions include. Check `rust-version` in the workspace [`Cargo.toml`][manifest] for the minimum Rust version.

| Target                                              | Compiler               |
| --------------------------------------------------- | ---------------------- |
| `x86_64-pc-windows-msvc`                            | [MSVC 2022][msvc]      |
| `x86_64-unknown-linux-gnu` with glibc 2.28 or later | [GCC 11 or later][gcc] |

```sh
cargo add --git https://github.com/Stanley5249/cpsat cpsat
```

The default build downloads the official OR-Tools binaries and compiles a small C++ bridge.

## Solve a model

Choose three integers between 0 and 2. The first two must differ. Maximize `x + 2y + 3z`. Save this program as `src/main.rs`.

```rust,no_run
use cpsat::prelude::*;
use cpsat::proto::SatParameters;

// From `solve_and_print_intermediate_solutions_sample_sat.py`.
fn main() -> cpsat::Result<()> {
    let mut model = CpModel::new();
    let [x, y, z] = std::array::from_fn(|_| model.new_var(0..=2));
    model.add(x.ne(y));
    model.maximize(x + 2 * y + 3 * z);

    let response = model.solve(&SatParameters::default())?;
    println!("{}", response.status());
    if let Some(solution) = response.solution() {
        let values = [x, y, z].map(|var| solution.value(var));
        println!("{values:?}, objective {}", response.objective_value);
    }
    Ok(())
}
```

Run `cargo run` to see the optimum.

```text
OPTIMAL
[1, 2, 2], objective 11
```

A successful call to `solve` can still report an infeasible model. `response.solution()` returns `Some` only for `OPTIMAL` or `FEASIBLE`. Use variables from the model you solved because each variable identifies a slot in that model.

## Follow the search

Use `CpSolver` when you need callbacks or cancellation. This function prints each new solution and limits the search to ten seconds.

```rust,no_run
use std::ops::ControlFlow;

use cpsat::prelude::*;
use cpsat::proto::{CpSolverResponse, SatParameters};

// From `solve_and_print_intermediate_solutions_sample_sat.py`.
fn solve_with_progress(model: &CpModel) -> cpsat::Result<CpSolverResponse> {
    let parameters = SatParameters::default().with_max_time_in_seconds(10.0);
    CpSolver::new(&parameters)
        .add_solution_callback(&mut |response| {
            println!("objective {}", response.objective_value);
            ControlFlow::Continue(())
        })
        .solve(model)
}
```

To cancel from another thread, pass a `StopHandle` to `with_stop_handle` and call `stop()` on a clone. A stopped handle also stops future solves that use it.

## Model data

`CpModel::proto_mut` gives you access to the underlying `CpModelProto` for fields the modeling API does not cover. [Buffa](https://github.com/anthropics/buffa) generates the model, parameter and response types. Unset optional parameters read as `None` in Rust. OR-Tools applies the defaults from the schema when solving.

The default features include `text` for Protobuf text format and `views` for callbacks. Keep `views` enabled even when you disable default features. Enable `json` for Proto3 JSON through Serde.

## Build and deployment

Set `ORTOOLS_ROOT` to the absolute path of an existing OR-Tools installation to use it instead of downloading binaries. To build from source, install [CMake](https://cmake.org/download/) and enable `build-libortools`. The default `download-libortools` feature takes effect when neither option applies.

When you deploy an executable, copy the OR-Tools shared libraries and license notices alongside it.

## Resources

- [Build and deployment]
- [Protobuf defaults]
- [Contributing]

[manifest]: https://github.com/Stanley5249/cpsat/blob/main/Cargo.toml
[msvc]: https://learn.microsoft.com/en-us/cpp/build/vscpp-step-0-installation?view=msvc-170
[gcc]: https://gcc.gnu.org/install/binaries.html
[Python API comparison]: https://github.com/Stanley5249/cpsat/blob/main/docs/parity.md
[Protobuf defaults]: https://github.com/Stanley5249/cpsat/blob/main/docs/buffa-proto2-defaults.md
[Build and deployment]: https://github.com/Stanley5249/cpsat/blob/main/docs/build.md
[Contributing]: https://github.com/Stanley5249/cpsat/blob/main/CONTRIBUTING.md

## License

Choose either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for cpsat. OR-Tools and the vendored `.proto` files use Apache-2.0.
