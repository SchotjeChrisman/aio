#!/usr/bin/env python3
"""A stand-in for Bridge's SMTP port in the dev setup: plain SMTP without AUTH on
127.0.0.1:1025 that files every mail it takes in the fixture mailbox's Sent folder, as Bridge
puts sent mail in Sent. Nothing leaves the machine.

Usage: fake_smtp.py <maildir> [port]
"""
import asyncio
import os
import sys
import time

HOST = "127.0.0.1"
DEFAULT_PORT = 1025
SENT_FOLDER = ".Sent"
# Maildir's info suffix for a seen mail: a sent copy is read already.
SEEN = ":2,S"


def deliver(maildir, message):
    """Writes into tmp and renames into cur, seen, as Maildir readers expect."""
    folder = os.path.join(maildir, SENT_FOLDER)
    for part in ("cur", "new", "tmp"):
        os.makedirs(os.path.join(folder, part), exist_ok=True)
    name = f"{time.time_ns()}.{os.getpid()}.fake-smtp"
    staged = os.path.join(folder, "tmp", name)
    with open(staged, "wb") as file:
        file.write(message)
    os.rename(staged, os.path.join(folder, "cur", name + SEEN))


async def session(maildir, reader, writer):
    async def reply(line):
        writer.write(line.encode() + b"\r\n")
        await writer.drain()

    await reply("220 fake-smtp ready")
    recipients = 0
    while line := await reader.readline():
        command = line.decode(errors="replace").strip().upper()
        if command.startswith(("EHLO", "HELO")):
            await reply("250 fake-smtp")
        elif command.startswith("MAIL FROM"):
            recipients = 0
            await reply("250 OK")
        elif command.startswith("RCPT TO"):
            recipients += 1
            await reply("250 OK")
        elif command == "DATA" and recipients:
            await reply("354 End data with <CR><LF>.<CR><LF>")
            lines = []
            while (data := await reader.readline()) not in (b".\r\n", b""):
                lines.append(data[1:] if data.startswith(b"..") else data)
            deliver(maildir, b"".join(lines))
            print(f"fake-smtp: filed a mail for {recipients} recipient(s) in Sent", flush=True)
            await reply("250 OK queued")
        elif command == "RSET":
            recipients = 0
            await reply("250 OK")
        elif command == "QUIT":
            await reply("221 Bye")
            break
        else:
            await reply("502 Not implemented")
    writer.close()


async def main(maildir, port):
    server = await asyncio.start_server(lambda r, w: session(maildir, r, w), HOST, port)
    print(f"fake-smtp: on {HOST}:{port}, filing mail in {maildir}/{SENT_FOLDER}", flush=True)
    async with server:
        await server.serve_forever()


if __name__ == "__main__":
    asyncio.run(main(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_PORT))
