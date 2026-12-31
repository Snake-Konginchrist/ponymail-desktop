# Contributing

English | [简体中文](CONTRIBUTING_zh.md)

Thank you for helping improve Pony Mail Desktop.

## Report a problem

Open an issue with your operating system, the mail provider's domain, what you did, what you expected and what happened. Remove passwords, authorization codes, message contents and personal addresses first.

For a security problem, open an issue that only asks for a private contact. Don't include the details or a proof of concept in public.

## Send a change

1. Discuss larger features in an issue before you start.
2. Keep each pull request to one topic and add tests for changed behavior.
3. Run every check below from the project root.

```sh
pnpm install --frozen-lockfile
pnpm build
pnpm exec playwright install chromium --only-shell
pnpm test
pnpm exec prettier --check src tests
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
```

Run `pnpm build` again before `pnpm test` whenever you change the interface. Automated tests use sample data only and must never connect to a real mailbox.

## Conventions

- Write code comments in Chinese and explain why, not what.
- Keep handwritten source files within 250 lines and lines within 300 characters.
- Add and remove dependencies with `pnpm add` / `pnpm remove`, `cargo add` / `cargo remove`, or `pnpm tauri add` / `pnpm tauri remove`. Don't edit lock files by hand.
- Add or change mail providers in the `config/providers` folder, not in code: `personal.json`, `business.json`, and one file per group of universities under `education`. List the address domains in `domains`, or leave it empty for business mail that uses each company's own domain. Check that the servers answer over TLS with a valid certificate before adding them. The files are built into the app, so rebuild after a change.
- Interface text goes through `t("…")` from `src/i18n.ts`, with the Chinese source text as the key. Add the translations to every file in `src/locales`.
- Treat all message content as untrusted. Never log passwords or message contents.
- Keep the MCP command and the command-line tool read-only and independent of the interface.
- Update the English and Chinese documents together.
- Generate icons from `public/pony.png` with `pnpm tauri icon public/pony.png`.

## Package installers

Maintainers start packaging by hand: open “打包安装包” (package installers) on the repository's Actions page and choose Run workflow. Pushing code or tags and opening pull requests never start it.

The workflow runs the tests and builds installers on macOS, Windows and Linux. Download them from the page for that run. If you select the option to create a draft release, the installers are attached to a draft named after the version in `tauri.conf.json`, for a maintainer to check and publish. Update that version before you release a new one.

### Release

Before the first release, the repository owner adds the secrets below to the repository's GitHub Actions secrets. The public update key in `src-tauri/tauri.conf.json` must match the private key. Packaging stops if any required secret is missing.

| Secret | Purpose |
| --- | --- |
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD` | Developer ID Application certificate |
| `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_P8` | Apple notarization |
| `TAURI_SIGNING_PRIVATE_KEY` | Signing updates |

Installed apps read `latest.json` from the latest public release, so they offer an update only after the draft is published. Back up the private update key: without it, installed apps can't update themselves any more.
