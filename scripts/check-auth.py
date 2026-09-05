#!/usr/bin/env python3
import asyncio, sys
sys.path.insert(0, "/home/assistant/.python/lib")
from telethon import TelegramClient
api_id = int(open("/home/assistant/.config/telegram/api_id").read().strip())
api_hash = open("/home/assistant/.config/telegram/api_hash").read().strip()
session = "/home/assistant/.config/telegram/user.session"
async def main():
    client = TelegramClient(session, api_id, api_hash)
    await client.connect()
    print("authorized", await client.is_user_authorized())
    if await client.is_user_authorized():
        me = await client.get_me()
        print(f"@{me.username} id={me.id} {me.first_name} {me.last_name or ''}")
    await client.disconnect()
asyncio.run(main())
