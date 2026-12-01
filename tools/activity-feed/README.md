# Activity feed

A small local web page that shows a running recorder's
`GET /activity/timeline` as a live feed, newest first, updated about once a
second. One Python file, standard library only (Python 3.11 or later).

This is a developer tool with no guarantees; see the repository README.

## Run

```powershell
$env:SCREENWISE_FEED_PASSWORD = '<choose a password>'   # optional
python tools\activity-feed\activity_feed.py `
    --data-dir <recorder data directory> `
    --cli <path to screenpipe.exe> `
    --api http://127.0.0.1:<recorder port>
```

Then open `http://127.0.0.1:8787/` and sign in as user `feed` (change with
`--user`) with that password. Without `SCREENWISE_FEED_PASSWORD`, a random
password is generated and printed once at startup. `--port` changes 8787.

For a local deployment, the data directory, CLI path and port are the
`data_directory`, `cli_executable` and `port` fields of
`.local/deployment/deployment.json`.

## How it works

- The recorder token is read the same way as the trial scripts:
  `screenpipe auth token --data-dir <dir>`, last line of the output. It stays
  in this process and is re-read once if the recorder answers 401/403 (for
  example after a restart). It is never printed or sent to the browser.
- The server listens on `127.0.0.1` only. Every path, including unknown ones
  and other methods, answers 401 with a generic realm unless the request has
  the right Basic-auth credentials and a loopback `Host` header, so a port
  scan learns nothing about what is listening. It forwards only timeline
  reads; the page cannot reach any other recorder route.
- A background thread reads the last 15 minutes once, then re-reads the
  recent tail every second and pushes changes to the page over server-sent
  events. Entries that may still change (a typing run grows until a 30 s
  pause; an entered-text range can widen) are re-read until they settle and
  replaced in place; entries that vanish from a re-read are removed.
- Privacy notices are not listed one by one. The recorder publishes one per
  channel and scope (the same decision for `screen` and `ocr`, once per
  monitor), which floods a feed. Instead the server keeps one plain-language
  recording state per monitor (the most restrictive current screen decision,
  ignoring per-frame text redaction) and adds a row only when that state
  changes and holds for 3 s. Monitors that change within 2 s share a row.
  Other notice types (microphone, keyboard, clipboard, clicks) are not shown.
  Monitors are numbered in the order the feed first sees them, not as Windows
  numbers them.
- Captured text is rendered as text, never HTML, under a strict
  Content-Security-Policy.

## Limits

- Delay is the poll interval plus the recorder's write-queue latency, about
  two seconds.
- Basic auth over plain HTTP is only acceptable because traffic never leaves
  loopback. Any local process that learns the password can read the feed.
- The page shows captured activity, including typed and clipboard text when
  those are recorded. Do not screen-share or record it.
- Rarely, a widened entered-text range can show twice for one poll before the
  next re-read replaces it.
