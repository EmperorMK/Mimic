# Mimic - Telegram as you

<p align="center"><img src="assets/mimic.jpg" alt="Mimic" width="640"></p>

[![Built with Ceraa](https://ceraa.auxlo.xyz/badge.svg)](https://ceraa.auxlo.xyz)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Telegram](https://img.shields.io/badge/telegram-MTProto-26A5E4)
![Platform](https://img.shields.io/badge/platform-linux-lightgrey)

Mimic puts your own Telegram account in the terminal. It speaks MTProto
directly through [grammers](https://codeberg.org/Lonami/grammers), keeps the
session in a local SQLite file, and gives you one binary for the everyday
jobs: listing dialogs and bots, sending messages as yourself, leaving spam
channels and blocking scam bots in bulk. No bot token, no browser, no
third-party service: your api_id, api_hash and session stay on your machine.

## Quickstart

Build from source (Rust 1.75 or newer):

```bash
cargo build --release
```

Put your app credentials in a config dir, with files readable only by you:

```bash
mkdir -p ~/.config/telegram
printf '123456789\n' > ~/.config/telegram/api_id      # from my.telegram.org
printf 'your_api_hash\n' > ~/.config/telegram/api_hash
printf '+15555555555\n' > ~/.config/telegram/phone
chmod 600 ~/.config/telegram/*
```

Log in. The code arrives in your Telegram app; type it at the prompt, never
into a chat:

```bash
./target/release/mimic login
```

A real run with no config present:

```console
$ mimic
usage: mimic <check-auth|login|list-dialogs [count]|list-bots [count]|send-message <chat> <text...>|leave <id...>|block <id...>>
$ echo $?
2
```

## Commands

| command | what it does |
|---|---|
| `check-auth` | print whether the stored session is logged in |
| `login` | request a code, sign in, handle 2FA |
| `list-dialogs [count]` | print `id \| name` for your chats |
| `list-bots [count]` | print only the bot entries |
| `send-message <chat> <text...>` | send as yourself (`me`, a username or a name) |
| `leave <id...>` | leave channels/groups and delete the dialogs |
| `block <id...>` | block users/bots, then delete their dialog |

## How it works

- the session is `mimic.session` (SQLite) in the config dir
- config dir: `TG_CONFIG_DIR`, else `~/.config/telegram`, else `/workspace/.config/telegram`
- phone: `TG_PHONE` or a `phone` file in the config dir
- built on grammers (MTProto client), tokio, and anyhow

## Security notes

- `mimic.session`, `api_id`, `api_hash` and `phone` are gitignored. Keep it that way.
- Login codes are single use. Never paste one into a Telegram chat, Telegram
  invalidates it; type it at the prompt.
- This tool acts as your account. Treat the session file like a password.
