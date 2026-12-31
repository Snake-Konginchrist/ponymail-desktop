# Contributing

English | [简体中文](CONTRIBUTING_zh.md)

Thank you for helping improve PonyMail Desktop.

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
- Treat all message content as untrusted. Never log passwords or message contents.
- Keep the MCP command read-only and independent of the interface.
- Update the English and Chinese documents together.
- Generate icons from `public/pony.png` with `pnpm tauri icon public/pony.png`.
