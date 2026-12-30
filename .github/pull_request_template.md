<!--
Thanks for contributing to aello! Keep changes focused (one topic per PR) and tick what applies.
-->

## Summary

<!-- What changed, and why? Link the issue with "Fixes #123" if there is one. -->

## How was this tested?

<!-- List the commands and checks you ran, and anything you could not run. -->

- [ ] `cargo test`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] Windows `cargo test` (for path, CRLF or `python`/`python3` changes)
- [ ] Manual check with `target/debug/aello` — describe:
- [ ] Site checks (`npm run lint` and `npm run build` in `aello-site`), if site content changed
- [ ] Not run / not applicable — explain:

## Compatibility and scope

<!-- Does this change a config key, the env dir or mirror layout, a hook or skill
name, the CLI surface, the 0.2 compatibility contract in CLAUDE.md, or existing
blueprints, repos and mirrors? Does it need a migration? Does it change
documented behaviour? -->

## Checklist

- [ ] I read [CONTRIBUTING.md](CONTRIBUTING.md) and agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
- [ ] My contribution is licensed under the repository's MIT OR Apache-2.0 terms ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
- [ ] Changes are focused (one topic) and include tests where behaviour changed.
- [ ] User-visible changes are documented: `README.md`, the relevant `docs/*.md`, `aello-site/src/content/{aello,home}.ts`, and a `CHANGELOG.md` bullet under `## [Unreleased]`.
- [ ] I did not hand-edit `VERSION`, the package version in `Cargo.toml`, or `Cargo.lock`'s `aello` version (the release workflow bumps them after merge), unless this PR is a deliberate minor or major bump.
- [ ] No secrets, tokens, real config or transcript contents, email addresses, home paths with a username, or private IPs are included. I did not use `--no-verify`.
- [ ] I checked the 0.2 compatibility contract in `CLAUDE.md`, and any copy I changed is accurate (no claims of a sandbox, macOS testing, or signed updates).

## Screenshots or recordings

<!-- For TUI, CLI or site changes, if helpful. Label demo or sample data and
seeded session titles; redact secrets and private paths. -->
