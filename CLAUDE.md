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
cargo test                                # ~624 tests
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
- Approval for one action does not carry to the next; publishing to crates.io needs an explicit
  ask each time (it cannot be undone).
- End commits with a `Co-Authored-By: Claude <model> <noreply@anthropic.com>` line. Write commit
  messages with `git commit -F file`: backticks in `-m "..."` get executed by the shell.
- They/them for people whose pronouns are unstated.
- When the owner is away, make sensible decisions and document them (commit messages/README).
- Keep README accurate (it is reviewed closely), with runnable (doctested) examples, and the
  test-count badge honest.
- m6502 stays MIT OR Apache-2.0.
- `~/electron-rs` (Acorn Electron emulator) and `~/m6502` are worked in separate sessions: don't
  edit them from here unless asked, and check `git status` there first.

## Gotchas

- **Host keys are tracked by physical position** (`ui::logic::PhysicalKeys`), not egui's
  `keys_down`: egui names a key by what it types (Shift+1 is `Exclamationmark`, which has no
  binding). Use `physical_key.unwrap_or(key)` for anything keyboard-related.
- **Tag the version commit, not HEAD after `git pull --rebase`**: CI's `[skip ci]` badge commit
  may be on top, and a tag there starts no Release run (v0.1.15 is tagged that way; harmless).
  If macOS jobs are cancelled after 15 min (no runner), `gh run rerun <id> --failed`.
- `cargo run --release atom-rs` passes `atom-rs` as the ROM folder ("can't find ROMs"); run with
  no args or `-- /path/to/roms`.
- macOS sed lacks GNU `0,/re/`; use `python3 -I` for multi-line edits.
- `cargo login` reads the token from stdin. Pushing workflow files needs `gh`'s `workflow` scope.
- An m6502 release is: bump version, push, `cargo publish`, tag `vX.Y.Z`.

## Parked ideas (nothing started; all would be work in `~/m6502`)

m6502 is meant to be a popular general crate shared by several emulators (a BBC Model B
emulator is a later idea).

- Trace-line formatter: nestest layout by default, configurable `TraceFormat` (case, `A:`/`A=`,
  flags, operand annotations, cycle column, HuC6280 MPRs). Only the nestest, Mesen, MAME and
  VICE layouts were verified, not Altirra, b-em or Mednafen. `disasm::disassemble(_for)` exists.
- README doctests of machine-specific RDY/SO uses (C64 badline, NES DMC DMA, 2600 WSYNC, 1541
  SO). Verify cycle numbers first.
- Re-measure the README bench figure ("about 120x") on a quiet machine.
