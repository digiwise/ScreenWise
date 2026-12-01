#!/usr/bin/env python3
"""Live activity feed for a local ScreenWise recorder.

Serves one page on 127.0.0.1 that shows GET /activity/timeline as a feed,
newest first, updated about once a second. The recorder's bearer token stays
in this process: the browser only ever talks to this server, which requires
HTTP Basic authentication on every path (401 otherwise) and forwards nothing
but timeline reads.

Standard library only; Python 3.11 or later. See README.md.
"""

import argparse
import base64
import hmac
import json
import os
import queue
import secrets
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timedelta, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

POLL_SECONDS = 1.0
# Typing runs merge across gaps up to 30 s, so anything that ended within this
# long may still grow and is re-read every poll.
SETTLE_SECONDS = 35
BACKFILL_MINUTES = 15
# Never re-read further back than this, however long an open run is.
MAX_REREAD_MINUTES = 30
PAGE_LIMIT = 1000
KEEP_ENTRIES = 2000
HTTP_TIMEOUT = 15
# Generic on purpose: a 401 should not tell a port scanner what is listening.
REALM = "restricted"


def utc_now():
    return datetime.now(timezone.utc)


def rfc3339(t):
    return t.astimezone(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def parse_time(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def read_token(cli, data_dir):
    """Same method as the trial scripts: last line of `screenpipe auth token`."""
    flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    out = subprocess.run(
        [cli, "auth", "token", "--data-dir", data_dir],
        capture_output=True, text=True, timeout=60, creationflags=flags,
    )
    lines = [line.strip() for line in out.stdout.splitlines() if line.strip()]
    if out.returncode != 0 or not lines:
        raise RuntimeError(f"`auth token` failed (exit {out.returncode})")
    return lines[-1]


# -- monitor recording status ---------------------------------------------
#
# The recorder publishes one notice per channel and scope: the same decision
# appears for `screen` and `ocr`, and once per monitor. The feed reduces them
# to one plain-language state per monitor (the most restrictive current
# decision) and shows a row only when that state changes and holds.

MONITOR_CHANNELS = {"screen", "ocr", "screen_storage"}
STATE_HOLD = timedelta(seconds=3)    # a change must hold this long to be shown
FOLD_WINDOW = timedelta(seconds=2)   # monitors changing together share a row
SEEN_TTL = timedelta(minutes=MAX_REREAD_MINUTES + 10)

RANK = {"stopped": 6, "failed": 5, "redacted": 4, "suppressed": 4, "deferred": 3,
        "active_window_only": 2, "partially_redacted": 1, "admitted": 0}
REASON_TEXT = {
    "excluded_foreground": "excluded app in front",
    "excluded_background": "excluded app open",
    "no_safe_window": "nothing else safe to record",
    "maximised_window_only": "a window is maximised",
    "outside_include_filter": "outside the include list",
    "screen_locked": "screen locked",
    "schedule_paused": "outside the recording schedule",
    "user_paused": "paused by you",
    "user_stopped": "stopped by you",
    "protected_content_matched": "protected content on screen",
    "content_protection_gate": "protected content on screen",
    "power_capture_paused": "paused to save power",
    "power_screenshots_disabled": "screenshots off to save power",
    "foreground_unavailable": "front window unknown",
    "foreground_not_enumerated": "front window unknown",
    "inconsistent_focus": "focus was changing",
    "window_metadata_unavailable": "window details unavailable",
    "accessibility_incomplete": "window details incomplete",
    "browser_url_unverified": "browser page could not be checked",
    "monitor_acquisition_failed": "could not capture this monitor",
    "active_window_acquisition_failed": "could not capture the window",
    "capture_check_failed": "capture check failed",
    "post_capture_check_failed": "capture check failed",
    "access_denied": "access denied",
    "disabled": "turned off",
    "device_unavailable": "monitor unavailable",
}


def describe(notice):
    """(rank, text) for one notice, in plain words."""
    cond = notice.get("condition", "")
    reasons = notice.get("reasons") or []
    apps = sorted(set(notice.get("excluded_apps") or []))
    excluded = {"excluded_foreground", "excluded_background"} & set(reasons)
    details = []
    for r in reasons:
        text = REASON_TEXT.get(r)
        if text and text not in details:
            details.append(text)
    why = (" — " + ", ".join(details)) if details else ""
    left_out = ", ".join(apps) or "excluded apps"
    rank = RANK.get(cond, 5)
    if cond == "admitted":
        if excluded:
            return 1, f"recording, leaving out {left_out}"
        return 0, "recording"
    if cond == "partially_redacted":
        return rank, "recording, some areas hidden"
    if cond == "active_window_only":
        return rank, "recording only the active window" + why
    if cond in ("redacted", "suppressed"):
        return rank, "not recording" + why + (f" ({left_out})" if excluded and apps else "")
    if cond == "deferred":
        return rank, "waiting" + why
    if cond == "stopped":
        return rank, "stopped" + why
    return rank, "capture problem" + why


class MonitorStatus:
    """Turns privacy notices into monitor status rows (feed entries)."""

    def __init__(self):
        self.seen = {}          # notice id -> start, so re-reads are not re-applied
        self.latest = {}        # (monitor, channel, source) -> (time, notice)
        self.labels = {}        # monitor id -> "Monitor N"
        self.shown = {}         # monitor -> text last shown
        self.pending = {}       # monitor -> (text, since)
        self.last_row = None    # the most recent status row, for folding

    def label(self, monitor):
        if monitor not in self.labels:
            self.labels[monitor] = f"Monitor {len(self.labels) + 1}"
        return self.labels[monitor]

    def current(self, monitor):
        """The most restrictive current decision for a monitor (global ones apply to all)."""
        best = None
        for (m, _, _), (at, notice) in self.latest.items():
            if m in (monitor, "all"):
                rank, text = describe(notice)
                if best is None or (rank, at) > best[:2]:  # equal severity: the newer reason
                    best = (rank, at, text)
        return best[2] if best else None

    def observe(self, notices, now):
        rows = []
        fresh = [n for n in notices if n["id"] not in self.seen]
        parsed = []
        for n in fresh:
            self.seen[n["id"]] = n["_start"]
            try:
                body = json.loads(n.get("text") or "")
            except ValueError:
                continue
            if not isinstance(body, dict) or body.get("channel") not in MONITOR_CHANNELS:
                continue
            if body.get("source") == "redaction":  # per-frame text redaction, not recording state
                continue
            scope = body.get("scope")
            monitor = scope.get("monitor") if isinstance(scope, dict) else "all"
            if monitor is None:
                continue
            parsed.append((n["_start"], monitor, body))
        # Number monitors in a stable order the first time they are seen together.
        for m in sorted({m for _, m, _ in parsed if m != "all"}):
            self.label(m)
        for at, monitor, body in sorted(parsed, key=lambda p: p[0]):
            rows += self.commit(at)
            self.latest[(monitor, body["channel"], body.get("source"))] = (at, body)
            for m in (self.labels if monitor == "all" else [monitor]):
                text = self.current(m)
                if text is None or text == self.shown.get(m):
                    self.pending.pop(m, None)
                elif self.pending.get(m, (None,))[0] != text:
                    self.pending[m] = (text, at)
        rows += self.commit(now)
        cutoff = now - SEEN_TTL
        self.seen = {k: v for k, v in self.seen.items() if v >= cutoff}
        return rows

    def commit(self, clock):
        """Show pending changes that have held long enough."""
        rows = []
        for m, (text, since) in sorted(self.pending.items(), key=lambda kv: kv[1][1]):
            if clock - since < STATE_HOLD:
                continue
            del self.pending[m]
            self.shown[m] = text
            row = self.last_row
            if row is None or since - parse_time(row["start"]) > FOLD_WINDOW:
                row = {"kind": "monitor_status", "start": rfc3339(since), "end": rfc3339(since),
                       "id": f"monitor|{rfc3339(since)}", "changes": {}}
                self.last_row = row
            row["changes"][self.labels[m]] = text
            rows.append(dict(row, changes=dict(row["changes"])))
        return rows


class Timeline:
    """Polls the recorder and keeps the recent entries, keyed for replacement."""

    def __init__(self, api, cli, data_dir):
        self.api = api.rstrip("/")
        self.cli = cli
        self.data_dir = data_dir
        self.token = None
        self.lock = threading.Lock()
        self.entries = {}  # id -> entry
        self.clients = set()
        self.status = {"ok": False, "message": "starting"}
        self.monitors = MonitorStatus()

    # -- recorder access -------------------------------------------------

    def fetch_range(self, start, end):
        """All entries for [start, end], following next_after."""
        entries, after = [], None
        while True:
            params = {"start": rfc3339(start), "end": rfc3339(end),
                      "limit": PAGE_LIMIT, "timezone": "utc"}
            if after:
                params["after"] = after
            page = self.get("/activity/timeline?" + urllib.parse.urlencode(params))
            entries.extend(page.get("entries", []))
            after = page.get("next_after")
            if not after:
                return entries

    def get(self, path):
        for attempt in (1, 2):
            if self.token is None:
                self.token = read_token(self.cli, self.data_dir)
            req = urllib.request.Request(self.api + path,
                                         headers={"Authorization": f"Bearer {self.token}"})
            try:
                with urllib.request.urlopen(req, timeout=HTTP_TIMEOUT) as resp:
                    return json.load(resp)
            except urllib.error.HTTPError as e:
                # A restarted recorder may have a new token: re-read it once.
                if e.code in (401, 403) and attempt == 1:
                    self.token = None
                    continue
                raise RuntimeError(f"recorder returned HTTP {e.code}") from None
        raise AssertionError("unreachable")

    # -- polling ---------------------------------------------------------

    def reread_start(self, now):
        """Earliest start that keeps every still-open or straddling entry whole."""
        start = now - timedelta(seconds=SETTLE_SECONDS * 2)
        floor = now - timedelta(minutes=MAX_REREAD_MINUTES)
        with self.lock:
            spans = [(e["_start"], e["_end"]) for e in self.entries.values()]
        moved = True
        while moved:
            moved = False
            for s, e in spans:
                if s < start <= e and s >= floor:
                    start, moved = s, True
        return max(start, floor)

    def poll_forever(self):
        first = True
        while True:
            now = utc_now()
            start = now - timedelta(minutes=BACKFILL_MINUTES) if first else self.reread_start(now)
            try:
                fresh = self.fetch_range(start, now)
                self.apply(start, fresh)
                self.set_status(True, "live")
                first = False
            except Exception as e:  # keep the feed up; report a fixed reason
                self.set_status(False, f"recorder unavailable: {type(e).__name__}: {e}"[:200])
            time.sleep(POLL_SECONDS)

    def apply(self, start, fresh):
        """The re-read range is authoritative: replace it and drop what vanished.

        Privacy notices are not shown as they are: they feed the monitor
        recording status, which adds its own entries."""
        incoming = {}
        notices = []
        for e in fresh:
            e["_start"], e["_end"] = parse_time(e["start"]), parse_time(e["end"])
            e["id"] = f'{e["kind"]}|{e["start"]}|{e.get("app") or ""}'
            if e["kind"] == "privacy_notice":
                notices.append(e)
            else:
                incoming[e["id"]] = e
        status_rows = self.monitors.observe(notices, utc_now())
        events = []
        with self.lock:
            for row in status_rows:
                row["_start"] = row["_end"] = parse_time(row["start"])
                row["_synthetic"] = True
                self.entries[row["id"]] = row
                events.append({"op": "upsert", "entry": self.public(row)})
            for key, old in list(self.entries.items()):
                if old["_start"] >= start and key not in incoming and not old.get("_synthetic"):
                    del self.entries[key]
                    events.append({"op": "remove", "id": key})
            for key, e in incoming.items():
                if self.entries.get(key, {}).get("_sig") != (sig := self.signature(e)):
                    e["_sig"] = sig
                    self.entries[key] = e
                    events.append({"op": "upsert", "entry": self.public(e)})
            if len(self.entries) > KEEP_ENTRIES:
                for key in sorted(self.entries, key=lambda k: self.entries[k]["_start"])[
                        :len(self.entries) - KEEP_ENTRIES]:
                    del self.entries[key]
        for event in events:
            self.broadcast(event)

    @staticmethod
    def signature(e):
        return json.dumps(Timeline.public(e), sort_keys=True)

    @staticmethod
    def public(e):
        return {k: v for k, v in e.items() if not k.startswith("_")}

    def set_status(self, ok, message):
        if self.status != {"ok": ok, "message": message}:
            self.status = {"ok": ok, "message": message}
            self.broadcast({"op": "status", **self.status})

    # -- subscribers -----------------------------------------------------

    def subscribe(self):
        q = queue.Queue(maxsize=10000)
        with self.lock:
            snapshot = sorted(self.entries.values(), key=lambda e: e["_start"])
            self.clients.add(q)
        q.put({"op": "status", **self.status})
        q.put({"op": "snapshot", "entries": [self.public(e) for e in snapshot]})
        return q

    def unsubscribe(self, q):
        with self.lock:
            self.clients.discard(q)

    def broadcast(self, event):
        with self.lock:
            clients = list(self.clients)
        for q in clients:
            try:
                q.put_nowait(event)
            except queue.Full:  # a stalled tab; it reconnects and gets a snapshot
                self.unsubscribe(q)


def make_handler(timeline, user, password, port):
    expected = "Basic " + base64.b64encode(f"{user}:{password}".encode()).decode()
    hosts = {f"127.0.0.1:{port}", f"localhost:{port}"}

    class Handler(BaseHTTPRequestHandler):
        server_version = ""
        sys_version = ""
        protocol_version = "HTTP/1.1"

        def log_message(self, fmt, *args):  # no paths or credentials in logs
            pass

        def authorized(self):
            given = self.headers.get("Authorization", "")
            return (self.headers.get("Host", "") in hosts
                    and hmac.compare_digest(given.encode(), expected.encode()))

        def send_plain(self, code, body, extra=()):
            data = body.encode()
            self.send_response(code)
            for k, v in extra:
                self.send_header(k, v)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self):
            if not self.authorized():
                return self.send_plain(401, "unauthorized",
                                       [("WWW-Authenticate", f'Basic realm="{REALM}", charset="UTF-8"')])
            path = urllib.parse.urlsplit(self.path).path
            if path == "/":
                return self.send_page()
            if path == "/feed":
                return self.send_feed()
            return self.send_plain(404, "not found")

        def do_POST(self):
            if not self.authorized():
                return self.do_GET()
            self.send_plain(405, "method not allowed")

        do_PUT = do_DELETE = do_PATCH = do_OPTIONS = do_HEAD = do_POST

        def security_headers(self):
            self.send_header("Content-Security-Policy",
                             "default-src 'none'; script-src 'self' 'nonce-{}'; style-src 'nonce-{}'; "
                             "connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
                             .format(self.nonce, self.nonce))
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Referrer-Policy", "no-referrer")
            self.send_header("Cache-Control", "no-store")

        def send_page(self):
            self.nonce = secrets.token_urlsafe(16)
            data = PAGE.replace("__NONCE__", self.nonce).encode()
            self.send_response(200)
            self.security_headers()
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def send_feed(self):
            q = timeline.subscribe()
            try:
                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream")
                self.send_header("Cache-Control", "no-store")
                self.send_header("Connection", "close")
                self.end_headers()
                while True:
                    try:
                        event = q.get(timeout=15)
                        chunk = f"data: {json.dumps(event)}\n\n"
                    except queue.Empty:
                        chunk = ": keepalive\n\n"
                    self.wfile.write(chunk.encode())
                    self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError, ConnectionAbortedError, OSError):
                pass
            finally:
                timeline.unsubscribe(q)
                self.close_connection = True

    return Handler


PAGE = r"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Activity feed</title>
<style nonce="__NONCE__">
:root { --bg:#fafafa; --fg:#1c1c1e; --muted:#6b6b70; --line:#e4e4e7; --card:#fff; --accent:#2563eb; --warn:#b45309; }
@media (prefers-color-scheme: dark) { :root { --bg:#111113; --fg:#ececee; --muted:#9a9aa2; --line:#2a2a2e; --card:#1a1a1d; --accent:#60a5fa; --warn:#f59e0b; } }
* { box-sizing:border-box; }
body { margin:0; background:var(--bg); color:var(--fg); font:14px/1.45 system-ui, sans-serif; }
header { position:sticky; top:0; background:var(--bg); border-bottom:1px solid var(--line); padding:10px 16px; display:flex; gap:12px; align-items:center; }
h1 { font-size:15px; margin:0; font-weight:600; }
#status { font-size:12px; color:var(--muted); }
#status.bad { color:var(--warn); }
#pause { margin-left:auto; font:inherit; font-size:12px; padding:3px 10px; border:1px solid var(--line); background:var(--card); color:var(--fg); border-radius:6px; cursor:pointer; }
main { max-width:860px; margin:0 auto; padding:8px 16px 40px; }
.row { display:grid; grid-template-columns:64px 22px 1fr; gap:8px; padding:7px 0; border-bottom:1px solid var(--line); }
.time { color:var(--muted); font-variant-numeric:tabular-nums; font-size:12px; padding-top:1px; }
.icon { text-align:center; }
.app { font-weight:600; margin-right:6px; }
.detail { overflow-wrap:anywhere; }
.text { white-space:pre-wrap; display:block; margin-top:2px; padding:4px 8px; background:var(--card); border:1px solid var(--line); border-radius:6px; font-size:13px; }
.meta { color:var(--muted); font-size:12px; margin-left:6px; }
.monitor .detail { color:var(--warn); }
.fresh { animation: fresh 1.2s ease-out; }
@keyframes fresh { from { background:color-mix(in srgb, var(--accent) 14%, transparent); } to { background:transparent; } }
#empty { color:var(--muted); padding:24px 0; }
</style></head>
<body>
<header><h1>Activity feed</h1><span id="status">connecting…</span><button id="pause" type="button">Pause</button></header>
<main><div id="empty">No activity in the last 15 minutes yet.</div><div id="list"></div></main>
<script nonce="__NONCE__">
"use strict";
const ICONS = { app_switch:"⇄", window_focus:"▢", click:"🖱", entered_text:"✎", typing:"⌨", clipboard:"📋", monitor_status:"🖥" };
const list = document.getElementById("list"), statusEl = document.getElementById("status");
const emptyEl = document.getElementById("empty"), pauseBtn = document.getElementById("pause");
const rows = new Map();          // id -> {el, entry}
let paused = false, held = [];

function span(cls, text) { const s = document.createElement("span"); s.className = cls; s.textContent = text; return s; }
function fmtTime(iso) { return new Date(iso).toLocaleTimeString([], { hour:"2-digit", minute:"2-digit", second:"2-digit" }); }
function secs(e) { return Math.round((new Date(e.end) - new Date(e.start)) / 1000); }

function render(e) {
  const row = document.createElement("div");
  row.className = "row" + (e.kind === "monitor_status" ? " monitor" : "");
  row.dataset.t = Date.parse(e.start);
  row.append(span("time", fmtTime(e.start)), span("icon", ICONS[e.kind] || "•"));
  const d = document.createElement("div"); d.className = "detail";
  if (e.app) d.append(span("app", e.app));
  switch (e.kind) {
    case "app_switch": d.append(document.createTextNode("switched" + (e.title ? " — " + e.title : ""))); break;
    case "window_focus": d.append(document.createTextNode("focused " + (e.title || "a window"))); break;
    case "click": d.append(document.createTextNode("clicked " + (e.element_name || e.element_role || "an element")));
      if (e.element_role && e.element_name) d.append(span("meta", e.element_role));
      if (e.count > 1) d.append(span("meta", "×" + e.count)); break;
    case "entered_text": d.append(document.createTextNode("entered text"), span("meta", secs(e) + " s, " + e.count + " events"));
      if (e.text) d.append(span("text", e.text)); break;
    case "typing": d.append(document.createTextNode("typed"), span("meta", secs(e) + " s, " + e.count + " events"));
      if (e.text) d.append(span("text", e.text)); break;
    case "clipboard": d.append(document.createTextNode("clipboard"));
      if (e.text) d.append(span("text", e.text)); break;
    case "monitor_status": {
      // Monitors that changed to the same state share a line.
      const byText = new Map();
      for (const [name, text] of Object.entries(e.changes || {})) {
        if (!byText.has(text)) byText.set(text, []);
        byText.get(text).push(name.replace("Monitor ", ""));
      }
      for (const [text, nums] of byText) {
        const line = document.createElement("div");
        const who = nums.length > 1 ? "Monitors " + nums.slice(0, -1).join(", ") + " and " + nums.at(-1) : "Monitor " + nums[0];
        line.append(span("app", who), document.createTextNode(text));
        d.append(line);
      }
      break;
    }
    default: d.append(document.createTextNode(e.kind));
  }
  row.append(d);
  return row;
}

function placeRow(el, t, animate) {
  let before = null;
  for (const child of list.children) { if (Number(child.dataset.t) < t) { before = child; break; } }
  list.insertBefore(el, before);
  if (animate) el.classList.add("fresh");
}

function upsert(e, animate) {
  const old = rows.get(e.id), el = render(e);
  if (old) { old.el.replaceWith(el); }
  else { placeRow(el, Date.parse(e.start), animate); }
  rows.set(e.id, { el, entry: e });
}

function remove(id) { const r = rows.get(id); if (r) { r.el.remove(); rows.delete(id); } }
function refreshEmpty() { emptyEl.style.display = rows.size ? "none" : "block"; }

function handle(ev) {
  switch (ev.op) {
    case "snapshot": list.replaceChildren(); rows.clear(); ev.entries.forEach(e => upsert(e, false)); break;
    case "upsert": upsert(ev.entry, true); break;
    case "remove": remove(ev.id); break;
    case "status": statusEl.textContent = ev.ok ? "live" : ev.message; statusEl.className = ev.ok ? "" : "bad"; return;
  }
  refreshEmpty();
}

pauseBtn.addEventListener("click", () => {
  paused = !paused; pauseBtn.textContent = paused ? "Resume" + (held.length ? " (" + held.length + ")" : "") : "Pause";
  if (!paused) { held.forEach(handle); held = []; }
});

function connect() {
  const src = new EventSource("/feed");
  src.onmessage = m => {
    const ev = JSON.parse(m.data);
    if (paused && ev.op !== "status") { held.push(ev); pauseBtn.textContent = "Resume (" + held.length + ")"; }
    else handle(ev);
  };
  src.onerror = () => { statusEl.textContent = "reconnecting…"; statusEl.className = "bad"; };
}
connect();
</script></body></html>
"""


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--data-dir", required=True, help="recorder data directory (for `auth token`)")
    p.add_argument("--cli", default="screenpipe", help="path to the screenpipe CLI (default: on PATH)")
    p.add_argument("--api", default="http://127.0.0.1:3030", help="recorder base URL (loopback only)")
    p.add_argument("--port", type=int, default=8787, choices=range(1, 65536), metavar="PORT",
                   help="port for this feed on 127.0.0.1 (default 8787)")
    p.add_argument("--user", default="feed", help="Basic-auth user name")
    args = p.parse_args()

    host = urllib.parse.urlsplit(args.api).hostname
    if host not in ("127.0.0.1", "localhost", "::1"):
        sys.exit("--api must be a loopback URL")

    password = os.environ.get("SCREENWISE_FEED_PASSWORD")
    generated = not password
    if generated:
        password = secrets.token_urlsafe(18)

    timeline = Timeline(args.api, args.cli, args.data_dir)
    try:
        timeline.token = read_token(args.cli, args.data_dir)
    except Exception as e:
        sys.exit(f"could not read the recorder token: {e}")

    server = ThreadingHTTPServer(("127.0.0.1", args.port), make_handler(timeline, args.user, password, args.port))
    server.daemon_threads = True
    threading.Thread(target=timeline.poll_forever, daemon=True).start()

    print(f"Activity feed: http://127.0.0.1:{server.server_address[1]}/")
    print(f"  user: {args.user}")
    print(f"  password: {password}" if generated else "  password: from SCREENWISE_FEED_PASSWORD")
    print("Ctrl+C to stop.", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
