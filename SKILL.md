---
name: tg-interaction
description: >
  Interact with Telegram as your user via MTProto (Telethon). Send messages, list dialogs, act as @emperormk01. Uses persistent user.session on big disk. Triggers: "send tg message", "message on telegram", "list my chats", "tg as me".
metadata:
  author: Auxlo XYZ
---

# TG Interaction

Act as your Telegram user via MTProto. Like `x-interaction` but for Telegram.

## Prerequisites

- `telethon` installed to `/home/assistant/.python/lib` (`pip install --target /home/assistant/.python/lib telethon qrcode[pil]`)
- Env and files on big disk: `/home/assistant/.config/telegram/api_id`, `api_hash`, `user.session` (600 perms)
- Fallback small disk: `/workspace/.config/telegram/*`
- API creds from https://my.telegram.org (api_id / api_hash)

## Auth Flow

1. `api_id` + `api_hash` stored to vault (`telegram:api_id`, `telegram:api_hash`) and to `/home/assistant/.config/telegram/*`
2. Phone `+2347034215810` → `send_code_request` → code via Telegram app (5 digits)
3. Do NOT paste raw 5-digit code in any Telegram chat (Telegram scans and invalidates). Send split like `3x5x0x3x9` or use QR
4. QR path: `client.qr_login()` → `/tmp/tg_qr.png` → `Settings` → `Devices` → `Link Desktop Device` (60s)
5. If `2FA` enabled, needs cloud password after QR/code. Disable 2FA temporarily or provide password off Telegram
6. Session file `user.session` persists on `/home` (96G, 64G free) — survives workspace wipes, unlike `/workspace` (5.9G)

Verified Sep 2026: `user.session` `28K` for `@emperormk01` `5967460976`, `HOME=/home/assistant` keeps browsers and sessions off small disk.

## Commands

### Send a message as you

```bash
PYTHONPATH=/home/assistant/.python/lib:$PYTHONPATH python3 scripts/send-message.py "chat or @username" "message text"
# example
PYTHONPATH=/home/assistant/.python/lib:$PYTHONPATH python3 scripts/send-message.py "me" "hello from user session"
```

### List dialogs

```bash
PYTHONPATH=/home/assistant/.python/lib:$PYTHONPATH python3 scripts/list-dialogs.py --count=20
```

### Check auth

```bash
PYTHONPATH=/home/assistant/.python/lib:$PYTHONPATH python3 scripts/check-auth.py
```

## Files (never commit)

- `/home/assistant/.config/telegram/user.session` (big disk, preferred)
- `/home/assistant/.config/telegram/api_id` + `api_hash` (600)
- QR at `/tmp/tg_qr*.png` (RAM, 60s)

## Troubleshooting

- `PhoneCodeExpiredError`: code shared in Telegram or took too long — use split `3x5x0x3x9` or QR, act within 30s
- `PasswordHashInvalidError`: 2FA password wrong — check caps, re-disable 2FA, or provide off Telegram
- `PHONE_NUMBER_INVALID`: use `+234...` international format
- `Two-steps verification is enabled`: provide password or disable 2FA for the login, then re-enable after
