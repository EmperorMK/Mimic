#!/usr/bin/env python3
import asyncio, sys
sys.path.insert(0, "/home/assistant/.python/lib")
from telethon import TelegramClient
api_id = int(open("/home/assistant/.config/telegram/api_id").read().strip())
api_hash = open("/home/assistant/.config/telegram/api_hash").read().strip()
session = "/home/assistant/.config/telegram/user.session"
import argparse
p = argparse.ArgumentParser()
p.add_argument("--count", type=int, default=20)
args = p.parse_args()
async def main():
    client = TelegramClient(session, api_id, api_hash)
    await client.connect()
    if not await client.is_user_authorized():
        print("NOT_AUTHORIZED")
        return
    me = await client.get_me()
    print(f"ME @{me.username} {me.first_name}")
    dialogs = await client.get_dialogs(limit=args.count)
    for d in dialogs:
        print(f"{d.id} | {d.name} | @{getattr(d.entity,'username','-')} | {d.unread_count} unread")
    await client.disconnect()
asyncio.run(main())
