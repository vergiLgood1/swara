# Contributing to Swara

Thanks for considering a contribution. Swara is an open source project and
welcomes bug reports, feature proposals, documentation improvements, and code
changes.

Please read [AGENTS.md](AGENTS.md) and [docs/PRD.md](docs/PRD.md) before making
larger changes so your work matches the project's scope and conventions.

## Ways to Contribute

- Report bugs with the [bug report form](https://github.com/vergiLgood1/swara/issues/new/choose).
- Propose features with the feature request form.
- Improve documentation, examples, or developer tooling.
- Submit focused pull requests for open issues.

For security vulnerabilities, do not open a public issue. Follow
[SECURITY.md](SECURITY.md).

## Development Setup

Requirements:

- Linux with a Wayland or X11 session and a Vulkan-capable GPU driver.
- Stable Rust toolchain via [rustup](https://rustup.rs) with `rustfmt` and `clippy`.
- GPUI development libraries (see the Debian/Ubuntu package list in
  [README.md](README.md#prerequisites)).
- PipeWire and `pipewire-pulse` running for the default user session.

Clone the repository and build:

```bash
git clone https://github.com/vergiLgood1/swara.git
cd swara
cargo build
cargo run
```

`cargo run` opens the GPUI UI against the PulseAudio protocol backend over
`pipewire-pulse`. Volume, mute, default-device, and stream-routing changes
affect the running audio server. Mock data remains available only to unit
tests, not to the app.

## Workflow

1. Open or find an issue describing the problem or feature.
2. Fork the repository and create a branch from `main`:
   - `feat/<short-description>` for features
   - `fix/<short-description>` for fixes
   - `docs/<short-description>` for documentation
3. Keep changes small and focused. Do not mix unrelated refactors.
4. Add or update tests when behavior changes.
5. Run the checks below before opening a pull request.
6. Open a pull request against `main` and fill in the template.

## Checks Before Opening a Pull Request

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo build --workspace --locked
```

CI runs the same checks.

## Commit Messages

Conventional Commits are recommended:

```text
feat: add stream volume control
fix: handle sink removal without panic
docs: update build instructions
ci: cache Cargo artifacts
```

Write the subject in the imperative mood and explain the reason for the change
in the body when it is not obvious.

## Pull Request Expectations

- Describe what changed and why.
- Link related issues.
- Include testing evidence and note anything not verified.
- Document breaking changes, configuration changes, or migration steps.
- Keep the diff reviewable.

## Licensing

Swara is dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).

By submitting a contribution, you agree that your contribution is licensed
under the same terms. No separate contributor license agreement is required.
Do not submit code you cannot license under these terms.

## Code of Conduct

All participants must follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
