# Telegram Saved Messages Exporter

A Rust CLI tool that exports your Telegram Saved Messages as daily markdown files, with media downloaded locally.

## Features

- Authenticates via phone number + code (with 2FA support)
- Exports messages as daily markdown files (`output/2024-01-15.md`)
- Downloads photos, documents, stickers, and videos to `output/media/` (skips already downloaded files)
- Handles non-downloadable media (contacts, polls, locations, dice, venues) as text placeholders
- Preserves text formatting (links, bold, italic, code) as markdown
- Preserves forwarded message attribution
- Streams message-by-message to avoid Telegram rate limits — each message is fetched, its media downloaded, and its markdown written before moving to the next
- Per-message progress output with message ID and text preview

## Prerequisites

- Rust toolchain (1.70+)
- A Telegram API ID and API hash from [my.telegram.org](https://my.telegram.org)

## Setup

1. Clone the repository

2. Create a `.env` file in the project root:

```
TELEGRAM_API_ID=12345678
TELEGRAM_API_HASH=your_api_hash_here
```

3. Build and run:

```sh
cargo run
```

On first run you'll be prompted to authenticate with your phone number and a login code. A session file (`telegram.session`) is saved so subsequent runs don't require re-authentication.

## Output

```
output/
  2024-01-15.md
  2024-01-16.md
  media/
    msg_12345.jpg
    msg_12346.mp4
    msg_12347.pdf
```

Each day file contains messages separated by horizontal rules:

```markdown
# Saved Messages - January 15, 2024

---

**14:30** | Message ID: 12345

Here is a [great article](https://example.com/article) worth reading

---

**15:00** | Message ID: 12346

> Forwarded from **Alice** on 2024-01-10

Check this out

[![photo](media/msg_12346.jpg)](media/msg_12346.jpg)

---
```

## Project Structure

| File | Purpose |
|------|---------|
| `src/main.rs` | CLI entry, Telegram auth, streaming message loop |
| `src/export.rs` | `ExportedMessage` struct, markdown rendering, day file I/O |
| `src/media.rs` | Media download, MIME-to-extension mapping, text placeholders |

## How It Works

The exporter uses [grammers](https://github.com/Lonami/grammers) to connect to the Telegram API. Messages are processed one at a time in a streaming fashion:

1. Fetch the next message from the Saved Messages iterator
2. Download any attached media to `output/media/`
3. Append the rendered markdown to the appropriate day file
4. Repeat

Day files are kept open in a `BTreeMap` so appending is efficient across interleaved dates. A trailing separator is written to each file after the loop completes.

Messages arrive from Telegram newest-first, so entries within each day file are in reverse chronological order.

## License

MIT
