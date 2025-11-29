# Repository Guidelines

## Environment Setup
Run `git submodule update --init --recursive` after cloning so the `engine/` code is available. Use `make tools` (or `make rustup` then `make trunk`) to install the nightly toolchain pinned to `nightly-2024-04-20`, add the `wasm32-unknown-unknown` target, and install Trunk 0.21.7 for WebAssembly builds. Ensure `cargo` and `trunk` binaries are on your `PATH` before invoking project Makefiles.

## Project Structure & Module Organization
Gameplay logic lives in `server/src/` (authoritative simulation) and `client/src/` (Yew-based renderer). Shared Rust types are under `common/src/`, and proc-macros live in `macros/src/`. Static assets, localization data, and HTML shells are stored in `client/data/` and `assets/`. The `makefiles/` directory provides shared build recipes, while perf tooling lives in the top-level `Makefile`.

## Build, Test, and Development Commands
- `make run_debug`: launches the Trunk dev build and runs the server with relaxed rate limits.
- `cd client && make release`: produces an optimized WASM bundle in `client/dist/`.
- `cd server && make run_release`: runs the MUSL-targeted release binary with high auth limits.
- `make fmt`: applies `cargo fmt` across client, common, macros, and server crates.
- `make server_perf_record`: builds the server and records a `perf` profile for analysis.

## Coding Style & Naming Conventions
We rely on Rust 2021 defaults: four-space indentation, `snake_case` for modules and functions, and `PascalCase` for types. Always run `make fmt` before committing; rustfmt is the source of truth for layout. Prefer explicit modules over glob imports, and keep feature flags scoped to the crate directories defined above.

## Testing Guidelines
Use `cargo test --manifest-path server/Cargo.toml` and `cargo test --manifest-path common/Cargo.toml` to exercise backend logic and shared utilities. Client tests can be run with `cargo test --manifest-path client/Cargo.toml --lib`, though most UI coverage is through manual playtesting after `make run_debug`. Add new tests alongside the code under `mod tests { ... }`, using descriptive function names like `handles_torpedo_damage()`.

## 沟通约定
所有协作沟通（包括评论与代码审查）优先使用中文，以保持团队信息同步。

## Commit & Pull Request Guidelines
Follow the existing short, imperative subject style (e.g., `Fix Makefiles (#244)`), referencing PR numbers or issues in parentheses. Each PR should include: a concise summary, testing notes (`make run_debug`, `cargo test`, etc.), and screenshots or perf data when UI or performance changes are involved. Keep diffs focused, document gameplay changes in `README.md` or relevant design docs, and request review before merging.
