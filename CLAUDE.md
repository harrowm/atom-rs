# atom-rs: notes for Claude

Cycle-accurate Acorn Atom emulator in Rust (eframe/egui, cpal). Licence GPL-2.0-only
(parts adapted from Atomulator), so the project stays GPL. GitHub: harrowm/atom-rs.

## The 6502 is a separate crate

The CPU is **`m6502` on crates.io** (`m6502 = { version = "0.4", features = ["serde"] }`),
source at https://github.com/harrowm/m6502 (local copy: `~/m6502`). `src/lib.rs`
re-exports it as `cpu`. Do not put CPU code back in this repo. To change the CPU:
work in `~/m6502`, publish a new version there, then `cargo update -p m6502` here.
The CPU test suites (SingleStepTests, Dormann) live in that repo, not here.

## Commands

cargo is not on PATH in the Bash tool; use
`export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"`.

```sh
cargo test                                # ~608 tests
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings
./scripts/make_all_games.sh               # game disks the tests/software.rs tests need
./scripts/check_coverage.sh               # after: cargo llvm-cov --no-report
```

Tests needing downloaded data print SKIPPED and pass; `REQUIRE_TEST_DATA=1` makes them fail
(CI sets it).

## Layout and rules

`src/machine/` (the Atom: memory map, 8255, 6522, 6847, tape, 8271/1770 disks, AtoMMC,
snapshots, debugger support) and `src/ui/` (egui). Dependency direction: `ui` -> `machine`
-> `cpu` (m6502). Readability over cleverness; doc comment on every module saying what
hardware it models. `coverage-floors.txt` holds per-module minimum coverage; floors only go up.

## CI and releases

- `.github/workflows/ci.yml`: lint, tests, coverage. CI commits `badges/*.svg` to master, so
  **`git pull --rebase` before pushing**.
- Release: bump `version` in Cargo.toml, commit, `git tag vX.Y.Z`, `git push --tags`;
  `release.yml` builds 6 targets and publishes the GitHub Release. Last release: v0.1.15 (also on crates.io; if the tag push starts no run, use `gh workflow run Release --ref vX.Y.Z`).

## Working agreements with the owner

- Commit/push/release only when asked (or told to proceed autonomously). Never publish to
  crates.io without being asked. Never send the owner's email to external services.
- End commits with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Write commit
  messages with `git commit -F file`: backticks in `-m "..."` get executed by the shell.
- They/them for people whose pronouns are unstated.
- When the owner is away, make sensible decisions and document them (commit messages/README).
- Keep README accurate (it is reviewed closely) and the test-count badge honest.

## Gotchas

- **Host keys are tracked by physical position** (`ui::logic::PhysicalKeys`), not egui's
  `keys_down`: egui names a key by what it types (Shift+1 is `Exclamationmark`, which has no
  binding). Use `physical_key.unwrap_or(key)` for anything keyboard-related.
- **Tag the version commit, not HEAD after `git pull --rebase`**: CI's `[skip ci]` badge commit
  may be on top, and a tag there starts no Release run (v0.1.15 is tagged that way; harmless).
  If macOS jobs are cancelled after 15 min (no runner), `gh run rerun <id> --failed`.
