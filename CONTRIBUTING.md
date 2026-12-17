# Contributing

## Workflow

1. Branch from `main`: `feat/...`, `fix/...`, `docs/...`, `chore/...`.
2. Open a pull request. Another team member reviews it before it is merged.
3. CI must be green: format, lint, tests and Wasm build.
4. Commit messages follow `<type>: <description>` (feat, fix, docs, test, chore, refactor, ci).

## Contracts

Requirements: Rust stable with the `wasm32v1-none` target, and stellar-cli 28.1.

```bash
rustup target add wasm32v1-none
cargo install --locked stellar-cli --version 28.1.0

cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
stellar contract build        # writes target/wasm32v1-none/release/*.wasm
```

If the local build is blocked (for example by Windows Smart App Control), download the Wasm that CI
builds: `gh run download <run-id> -n wasm`.

Every rule from [`docs/rules.md`](docs/rules.md) that a contract enforces needs a test whose name
starts with the rule ID.

### Deploying to testnet

```bash
stellar keys generate --global machea-admin --network testnet --fund
stellar contract deploy --wasm target/wasm32v1-none/release/assembly.wasm \
  --source machea-admin --network testnet -- --admin machea-admin
```

Write the deployed contract IDs in the README, never the keys.

## Security

- Never commit secret keys (`S...`), seed phrases or `.env` files. Never share them by chat or email.
- No real resident data anywhere in this repository. The prototype uses one synthetic complex.
- The team wallet's signers keep their own keys; nobody holds another person's key.
