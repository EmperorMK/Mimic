# Mimic (Rust)

Rust port of the Mimic Telegram userbot (originally Telethon scripts in `../scripts`).

## Layout

- `src/config.rs` - config dir resolution (`TG_CONFIG_DIR`, then `/home/assistant/.config/telegram`, then `/workspace/.config/telegram`), `api_id`/`api_hash` loading, phone lookup (`TG_PHONE` or `phone` file)
- `src/main.rs` - CLI: `check-auth`, `login`, `list-dialogs [count]`, `send-message <chat> <text...>`

## Build

This is written on a small box that only writes code; compilation happens in a
LagrangeCloud sandbox:

```bash
cargo build --manifest-path rust/Cargo.toml
```

The session is a SQLite file (`mimic.session`) next to `api_id`/`api_hash`.
The Telethon `user.session` cannot be reused - a Rust login creates a new session.

## Run

```bash
mimic check-auth
mimic login            # asks for the code; never paste it into a Telegram chat
mimic list-dialogs 20
mimic send-message me "hello from rust"
```
