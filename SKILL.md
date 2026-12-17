---
name: Mimic
description: >
  Interact with Telegram as your user via MTProto (Rust + grammers). Send messages, list dialogs, act as @emperormk01. Triggers: "send tg message", "message on telegram", "list my chats", "tg as me".
metadata:
  author: Auxlo XYZ
---

# Mimic

Act as your Telegram user via MTProto. Rust port of the old Telethon scripts.

## Prerequisites

- `mimic` binary: `cargo build` (compilation happens in the LagrangeCloud sandbox; this box only writes code)
- Config on big disk: `<config>/api_id`, `api_hash`, optional `phone` (600 perms); session `mimic.session` (SQLite) is created on login
- Fallback config dir: `/workspace/.config/telegram`; override with `TG_CONFIG_DIR`
- API creds from https://my.telegram.org (api_id / api_hash)
- Phone from `TG_PHONE` or a `phone` file - never hardcoded

## Auth flow

1. `mimic login` reads the phone, calls `send_code_request`, and waits for the code
2. The code arrives in the Telegram app (5 digits). Do NOT paste it in any Telegram chat (Telegram scans and invalidates it). Type it at the local terminal prompt; if it ever has to travel through a chat, send it split like `3x5x0x3x9`
3. 2FA: if enabled, `login` asks for the password after the code (it shows the hint); enter it at the terminal prompt

## Commands

```bash
mimic check-auth
mimic send-message "chat or @username" "message text"
mimic send-message me "hello from rust"
mimic list-dialogs 20
```

## Files (never commit)

- `<config>/mimic.session`
- `<config>/api_id`, `api_hash`, `phone`

`.gitignore` covers all of them.

## Troubleshooting

- Code expired: it was shared in Telegram or took too long - act within ~30s
- 2FA password error: check caps, re-disable 2FA, or supply the password off Telegram
- Phone number invalid: use the `+234...` international format
