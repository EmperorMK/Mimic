# Mimic — Telegram as you

[![Built with Ceraa](https://ceraa.auxlo.xyz/badge.svg)](https://ceraa.auxlo.xyz)

Private skill to act as `@emperormk01` via MTProto. Same pattern as `x-interaction` but for Telegram.

- Big disk: `/home/assistant/.config/telegram/user.session` (28K, 600 perms, 64G free)
- Small disk fallback: `/workspace/.config/telegram`
- `qrcode` + `telethon` in `/home/assistant/.python/lib` (not `/workspace`)

## Quick test

```bash
PYTHONPATH=/home/assistant/.python/lib:$PYTHONPATH python3 scripts/check-auth.py
PYTHONPATH=/home/assistant/.python/lib:$PYTHONPATH python3 scripts/send-message.py "me" "hello from user"
```
