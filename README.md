# Mimic — Telegram as you

[![Built with Ceraa](https://ceraa.auxlo.xyz/badge.svg)](https://ceraa.auxlo.xyz)

Private skill to act as `@emperormk01` via MTProto, written in Rust with [grammers](https://codeberg.org/Lonami/grammers).

- Config: `api_id` / `api_hash` (+ optional `phone`) in the config dir; the session is `mimic.session` (SQLite, created on login)
- Config dir: `TG_CONFIG_DIR`, else `/home/assistant/.config/telegram`, else `/workspace/.config/telegram`
- Phone: `TG_PHONE` or a `phone` file in the config dir

## Build

This is written on a small box that only writes code; compilation happens in a
LagrangeCloud sandbox:

```bash
cargo build
```

## Usage

```bash
mimic check-auth
mimic login                 # asks for the code; never paste it into a Telegram chat
mimic list-dialogs 20
mimic send-message me "hello from rust"
```
