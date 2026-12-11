# CLAUDE.md — autumn-plugin-graphql

Production-grade GraphQL plugin for the Autumn web framework, built on
async-graphql 7. One crate, published as `autumn-plugin-graphql`.

## Commands

CI runs each gate through `cargo xtask <task>` (`xtask/src/repo.rs`). `cargo xtask list` shows the commands. `cargo xtask ci` runs all CI tasks in order. A new CI step is a task plus one `run: cargo xtask <task>` line. Do not put logic in the YAML.

- Format: `cargo fmt --all` (CI: `cargo xtask fmt`)
- Lint: `cargo xtask clippy` (both feature sets; pedantic + nursery are on in `Cargo.toml`)
- Test: `cargo xtask test` (with `test-support`, then with `boxed-trait` too)
- Test against Autumn `main`: `cargo xtask autumn-main`
- Coverage: `cargo xtask coverage` (85% of the lines)
- Example: `cargo run --example notes`

Targets `autumn-web` 0.11 (ADR 0007). Bumping the Autumn series means bumping
the dependency **and** `SUPPORTED_AUTUMN_WEB` together — Autumn's contract
gate panics at `AppBuilder::plugin` on a mismatch.

## Layout

See `docs/architecture.md`. In short: `plugin.rs` (builder + `Plugin` impl),
`config.rs` (`[graphql]`), `pipeline.rs` (the only road to the executor),
`limits.rs` (analyzer), `persisted.rs`, `error.rs`, `context.rs`,
`transport/{http,ws,sse}.rs`, `metrics.rs`, `sdl.rs`, `testing.rs`.

## Rules

- README Rust snippets are doctests. Make them compile; use `no_run`, not `ignore`.
  `tests/doc_snippets.rs` checks the TOML snippets and the version pins in the docs.
- **Every transport goes through `Pipeline::prepare`.** New transports use
  `execute_one` or `GuardedExecutor`; never call the executor directly.
- **Every error leaving the plugin has `extensions.code`.** New refusal
  kinds get a constant in `error::codes` and a row in the README.
- **The analyzer is attacker-facing.** Keep it total (saturating arithmetic,
  bounded recursion) and keep `tests/limits_properties.rs` in step with any
  change to what it measures.
- **Config:** new settings go in `config.rs` with a production-safe default,
  a doc comment, validation if a value can misbehave, and a line in the
  README's TOML block. Env overrides come for free (leaf-key derivation).
- **No `unwrap`/`expect`/`panic!` in library code**; tests may use them.
- **Metric names must not start with `autumn_`** — the framework registry
  rejects that namespace silently.
- No behaviour without a test. HTTP behaviour → `tests/http.rs`; streams →
  `tests/streaming.rs`; persisted → `tests/persisted.rs`; framework fit →
  `tests/conformance.rs`.
- Record significant decisions as `docs/adr/NNNN-*.md`.

## Autumn API notes (0.8)

- `AppBuilder::run` panics when no typed routes are registered; nested
  routers do not count.
- `AppBuilder::with_extension` stores on the builder only; values reach
  `AppState` through `state_initializer` / `AppState::insert_extension`.
- `TestApp` runs plugin startup hooks but not shutdown hooks; test draining
  through `GraphqlPlugin::drain_handle`.
