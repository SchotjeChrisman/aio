#!/usr/bin/env python3
"""Writes the fixture mailbox: 15 invented mails in 8 threads, December 2026, into
dev/state/maildir. Run it with the fixture IMAP server stopped (dev/dovecot/stop.sh): it
replaces the whole Maildir, Dovecot's index files included."""

import shutil
from datetime import datetime, timedelta, timezone
from email.message import EmailMessage
from email.utils import format_datetime
from pathlib import Path

MAILDIR = Path(__file__).resolve().parent.parent / "state" / "maildir"
OWNER = ("Fixture Owner", "fixture@example.org")
DOMAIN = "example.org"
ZONE = timezone(timedelta(hours=1))

PEOPLE = {
    "orla": ("Orla Venn", "orla.venn@example.org"),
    "bram": ("Bram Kettle", "bram.kettle@example.org"),
    "suki": ("Suki Marlow", "suki.marlow@example.org"),
    "dev": ("Dev Tamsin", "dev.tamsin@example.org"),
    "pia": ("Pia Holloway", "pia.holloway@example.org"),
    "rafe": ("Rafe Linden", "rafe.linden@example.org"),
    "news": ("The Allotment Letter", "letter@news.example.org"),
    "desk": ("Harbour Library", "desk@library.example.org"),
}

# (thread, sender, day, hour, minute, subject, text, read); the first mail of a thread
# starts it, every later one answers the one before it.
MAILS = [
    ("market", "orla", 1, 9, 12, "Plans for the winter market",
     "Hi,\n\nThe winter market is on the 19th. Shall we share a stall again?\n\nOrla", True),
    ("market", "bram", 1, 14, 3, "Re: Plans for the winter market",
     "Count me in. I can bring the folding table and the lights.\n\nBram", True),
    ("market", "suki", 2, 8, 47, "Re: Plans for the winter market",
     "I'll make the price cards. Who keeps the cash box this year?\n\nSuki", True),
    ("market", "orla", 3, 18, 20, "Re: Plans for the winter market",
     "I'll keep the cash box. Setup starts at seven, see you there.\n\nOrla", False),
    ("bike", "dev", 4, 11, 5, "Your bike is ready",
     "Hello,\n\nThe new chain is on and the brakes are adjusted. Pick it up any day this week.\n\nDev", True),
    ("bike", "dev", 5, 16, 30, "Re: Your bike is ready",
     "We close early on Friday, at four.\n\nDev", True),
    ("choir", "pia", 6, 19, 0, "Choir rehearsal moved to Thursday",
     "Dear all,\n\nThis week we rehearse on Thursday instead of Wednesday, same time.\n\nPia", True),
    ("choir", "rafe", 7, 7, 55, "Re: Choir rehearsal moved to Thursday",
     "Thanks Pia, I'll bring the new scores.\n\nRafe", False),
    ("allotment", "news", 8, 6, 0, "The Allotment Letter, December", None, False),
    ("library", "desk", 9, 10, 15, "Two books due next week",
     "Hello,\n\nTwo books are due on 16 December. You can renew them at the desk or online.\n\nHarbour Library", True),
    ("recipe", "suki", 10, 20, 41, "The bread recipe",
     "Here is the recipe I promised, in the attached file.\n\nSuki", True),
    ("recipe", "bram", 11, 9, 2, "Re: The bread recipe",
     "Thank you! Does it work with rye flour too?\n\nBram", False),
    ("trip", "rafe", 12, 13, 14, "Train times for the coast trip",
     "The 8:40 gets us there by eleven. The last train back leaves at 21:10.\n\nRafe", True),
    ("trip", "orla", 13, 15, 0, "Re: Train times for the coast trip",
     "Let's take the 8:40. I'll book the tickets tonight.\n\nOrla", True),
    ("keys", "pia", 14, 17, 33, "Spare keys",
     "I left the spare keys with your neighbour at number 12.\n\nPia", False),
]

NEWSLETTER_HTML = """<html><body>
<h1>The Allotment Letter</h1>
<p>December is for planning: order seeds early and <b>clean your tools</b>.</p>
<p>The shared shed gets a new lock on the 20th.</p>
</body></html>
"""

RECIPE_FILE = b"Bread\n\n500 g flour\n350 g water\n10 g salt\n5 g yeast\n"


def message_id(thread: str, number: int) -> str:
    return f"<{thread}.{number}@{DOMAIN}>"


def build(index: int, mail: tuple, earlier: list) -> EmailMessage:
    thread, sender, day, hour, minute, subject, text, _read = mail
    message = EmailMessage()
    name, address = PEOPLE[sender]
    message["From"] = f"{name} <{address}>"
    message["To"] = f"{OWNER[0]} <{OWNER[1]}>"
    message["Subject"] = subject
    message["Date"] = format_datetime(datetime(2026, 12, day, hour, minute, tzinfo=ZONE))
    message["Message-ID"] = message_id(thread, index)
    if earlier:
        message["In-Reply-To"] = earlier[-1]
        message["References"] = " ".join(earlier)
    if text is None:
        message.set_content(NEWSLETTER_HTML, subtype="html")
    else:
        message.set_content(text)
    if thread == "recipe" and not earlier:
        message.add_attachment(RECIPE_FILE, maintype="text", subtype="plain", filename="bread.txt")
    return message


def write_maildir() -> int:
    if MAILDIR.exists():
        shutil.rmtree(MAILDIR)
    for folder in ("cur", "new", "tmp"):
        (MAILDIR / folder).mkdir(parents=True)
    threads: dict[str, list[str]] = {}
    for index, mail in enumerate(MAILS, start=1):
        thread, read = mail[0], mail[7]
        earlier = threads.setdefault(thread, [])
        message = build(index, mail, list(earlier))
        earlier.append(message["Message-ID"])
        flags = "S" if read else ""
        name = f"{1796083200 + index}.fixture{index:02}.aio:2,{flags}"
        (MAILDIR / "cur" / name).write_bytes(message.as_bytes())
    return len(MAILS)


if __name__ == "__main__":
    count = write_maildir()
    print(f"Wrote {count} mails in {len({mail[0] for mail in MAILS})} threads to {MAILDIR}")
