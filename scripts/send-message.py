#!/usr/bin/env python3
import asyncio, sys
sys.path.insert(0, "/home/assistant/.python/lib")
from telethon import TelegramClient
import pathlib

api_id = int(open("/home/assistant/.config/telegram/api_id").read().strip())
api_hash = open("/home/assistant/.config/telegram/api_hash").read().strip()
session = "/home/assistant/.config/telegram/user.session"

if len(sys.argv) < 3:
    print('Usage: send-message.py "chat or @username" "message text"')
    sys.exit(1)

target = sys.argv[1]
text = sys.argv[2]

async def main():
    client = TelegramClient(session, api_id, api_hash)
    await client.connect()
    if not await client.is_user_authorized():
        print("NOT_AUTHORIZED")
        await client.disconnect()
        sys.exit(1)
    msg = await client.send_message(target, text)
    print(f"SENT {msg.id} to {target}")
    await client.disconnect()

asyncio.run(main())
