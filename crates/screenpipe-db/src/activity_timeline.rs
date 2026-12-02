//! Merged, readable activity timeline built from stored `ui_events` rows.
//!
//! This is the single place that decides how raw input events combine into
//! timeline entries and how the timeline is paged; the
//! `DatabaseManager::get_activity_timeline` read runs [`timeline_read_sql`]
//! and hands the rows to [`page_timeline_read`], and the
//! `GET /activity/timeline` route only validates and serializes. The merge is
//! pure: it reads only the fields of the rows it is given. A missing app,
//! title or element label stays `None`; nothing is inferred from neighbouring
//! events except where a rule below says two stored rows describe the same
//! focus change (same non-null app, within [`FOCUS_JOIN_MAX_GAP`]) or the
//! same click. On Windows a click may be stored in two halves with one
//! timestamp: the hook's row (app; an element only if it attached the focused
//! one) and the element lookup's row (element, no app). An instant holding
//! exactly one unlabelled hook row, exactly one element row and no privacy
//! notice becomes one click entry with the app and the element; a hook row
//! that already has an element is not joined. The lookup runs after the
//! click; the recorder keeps its element only while the window in front at the
//! click is still in front and belongs to the row's app, but rows stored by
//! earlier builds lack that check. Apart from that join, rows
//! without an app are never merged, collapsed, joined or folded, and no entry
//! spans a `privacy_notice` row.
//!
//! Paging is over stored rows, not entries: every page consumes the stored
//! rows with `timestamp` in `[after, next_after)` and returns exactly the
//! entries built from those rows. The cursor is always a stored row timestamp
//! whose rows are all still unconsumed, so no row is returned twice, none is
//! skipped and every page makes progress. A run (or an edit's folded
//! keystrokes, or an app switch and its focus row) that crosses a page
//! boundary is split there.
//!
//! Privacy: `text` carries stored keyboard/clipboard text, exactly as the
//! existing `/activity/ui-events` endpoint returns it. Never log it.

use std::collections::{BTreeSet, HashMap};

use chrono::{DateTime, Duration, Utc};
use oasgen::OaSchema;
use serde::Serialize;
use sqlx::{sqlite::SqliteRow, FromRow, Row};

/// `event_type` values the timeline reads. `move` and `scroll` are left out
/// on purpose: they carry no readable content and would flood the output.
const TIMELINE_EVENT_TYPES_SQL: &str =
    "'click','key','text','app_switch','window_focus','clipboard','text_edit','privacy_notice'";

/// Most stored rows read per page (plus the rest of the last instant read).
pub const TIMELINE_MAX_RAW_ROWS: usize = 20_000;

/// Stored rows to read for a page of `limit` entries: enough for typing
/// folded many rows to an entry, without reading (and then dropping) the
/// full [`TIMELINE_MAX_RAW_ROWS`] for every small page. A page whose rows
/// make fewer entries is still complete; the next page continues after it.
pub fn timeline_row_cap(limit: usize) -> usize {
    limit.saturating_mul(16).clamp(1, TIMELINE_MAX_RAW_ROWS)
}

/// A `window_focus` joins the `app_switch` before it only within this gap.
pub const FOCUS_JOIN_MAX_GAP: Duration = Duration::seconds(2);
/// Consecutive `text`/`key` events in one app merge while gaps stay within this.
pub const TYPING_MERGE_MAX_GAP: Duration = Duration::seconds(30);

/// Raw `ui_events` columns the timeline needs (a subset of what
/// `/activity/ui-events` and `search_ui_events` already expose).
#[derive(Debug, Clone, FromRow)]
pub struct TimelineEventRow {
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub text_content: Option<String>,
    pub app_name: Option<String>,
    pub window_title: Option<String>,
    pub element_role: Option<String>,
    pub element_name: Option<String>,
}

/// One row of [`timeline_read_sql`]: a stored row plus the timestamp of the
/// first stored row after the read (the same on every row; `None` when the
/// read reached the end of the range).
#[derive(Debug, Clone)]
pub(crate) struct TimelineReadRow {
    pub row: TimelineEventRow,
    pub rest_from: Option<DateTime<Utc>>,
}

impl<'r> FromRow<'r, SqliteRow> for TimelineReadRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            row: TimelineEventRow::from_row(row)?,
            rest_from: row.try_get("rest_from")?,
        })
    }
}

/// The read for one page. Binds `?1` = [`timeline_read_from`], `?2` = range
/// end (inclusive), `?3` = row cap.
///
/// It reads the first `?3` matching rows by `(timestamp, id)` and then every
/// remaining row of the last instant read, so an instant is never split
/// between reads. `rest_from` (the first stored timestamp after that instant)
/// is computed in the same statement, so both come from one snapshot, and the
/// timestamps are compared as stored, never re-encoded.
pub(crate) fn timeline_read_sql() -> String {
    let types = TIMELINE_EVENT_TYPES_SQL;
    format!(
        r#"
        WITH page AS (
            SELECT timestamp FROM ui_events
            WHERE timestamp >= ?1 AND timestamp <= ?2 AND event_type IN ({types})
            ORDER BY timestamp ASC, id ASC
            LIMIT ?3
        ),
        bound AS (SELECT MAX(timestamp) AS last FROM page)
        SELECT event_type, timestamp, started_at, text_content, app_name,
               window_title, element_role, element_name,
               (SELECT u.timestamp FROM ui_events u
                WHERE u.timestamp > (SELECT last FROM bound) AND u.timestamp <= ?2
                  AND u.event_type IN ({types})
                ORDER BY u.timestamp ASC
                LIMIT 1) AS rest_from
        FROM ui_events
        WHERE timestamp >= ?1 AND timestamp <= (SELECT last FROM bound)
          AND event_type IN ({types})
        ORDER BY timestamp ASC, id ASC
        "#
    )
}

/// Where a page's read starts: the cursor, but never before `start`.
pub fn timeline_read_from(start: DateTime<Utc>, after: Option<DateTime<Utc>>) -> DateTime<Utc> {
    after.map_or(start, |a| a.max(start))
}

/// What a timeline entry describes.
#[derive(OaSchema, Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TimelineKind {
    /// An `app_switch`, with the title of its joined `window_focus` if any.
    AppSwitch,
    /// A `window_focus` not joined to an app switch; `title` may be null.
    WindowFocus,
    /// A click, or a run of unlabelled clicks in one app (`count`).
    Click,
    /// A `text_edit`: the field's text after an edit spanning `start..end`.
    EnteredText,
    /// `text`/`key` events in one app not folded into an `entered_text`.
    Typing,
    Clipboard,
    PrivacyNotice,
}

/// One merged timeline entry. `end == start` for instantaneous entries.
#[derive(OaSchema, Debug, Clone, PartialEq, Serialize)]
pub struct TimelineEntry {
    pub kind: TimelineKind,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub app: Option<String>,
    pub title: Option<String>,
    pub element_role: Option<String>,
    pub element_name: Option<String>,
    pub text: Option<String>,
    /// Source events merged into the entry (collapsed clicks, typing events,
    /// or keystroke events folded into an `entered_text` edit); at least 1.
    pub count: u32,
}

/// One page of the timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelinePage {
    /// Ordered by `start` within the page.
    pub entries: Vec<TimelineEntry>,
    /// Pass as the next request's `after` to continue; `None` when complete.
    pub next_after: Option<DateTime<Utc>>,
}

fn is_typing(kind: &str) -> bool {
    kind == "text" || kind == "key"
}

fn point(kind: TimelineKind, r: &TimelineEventRow) -> TimelineEntry {
    TimelineEntry {
        kind,
        start: r.timestamp,
        end: r.timestamp,
        app: r.app_name.clone(),
        title: r.window_title.clone(),
        element_role: None,
        element_name: None,
        text: r.text_content.clone(),
        count: 1,
    }
}

fn edit_start(r: &TimelineEventRow) -> DateTime<Utc> {
    r.started_at.unwrap_or(r.timestamp).min(r.timestamp)
}

/// No fold reaches across a privacy notice or a row without an app.
fn breaks_fold(r: &TimelineEventRow) -> bool {
    r.event_type == "privacy_notice" || r.app_name.is_none()
}

/// Typing rows an entered-text edit absorbs: same non-null app, inside the
/// edit's `[started_at, timestamp]` range, with no fold-breaking row between
/// them; the earliest-ending (earliest-stored) such edit wins. Returns (folded rows, count per edit).
fn fold_typing_into_edits(rows: &[TimelineEventRow]) -> (Vec<bool>, Vec<u32>) {
    let n = rows.len();
    let mut folded = vec![false; n];
    let mut edit_counts = vec![0u32; n];

    // Nearest fold-breaking row at/after and at/before each index.
    let mut next_break = vec![n; n + 1];
    for i in (0..n).rev() {
        next_break[i] = if breaks_fold(&rows[i]) {
            i
        } else {
            next_break[i + 1]
        };
    }
    let mut prev_break: Vec<Option<usize>> = vec![None; n];
    let mut last = None;
    for (i, r) in rows.iter().enumerate() {
        if breaks_fold(r) {
            last = Some(i);
        }
        prev_break[i] = last;
    }

    let mut edits: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.event_type == "text_edit" && r.app_name.is_some())
        .map(|(i, _)| i)
        .collect();
    edits.sort_by_key(|&e| edit_start(&rows[e]));

    // One sweep in timestamp order: edits open at their start; per app, the
    // open edits are ordered by (end, row index) and drop out once ended.
    let mut open: HashMap<&str, BTreeSet<(DateTime<Utc>, usize)>> = HashMap::new();
    let mut next_edit = 0;
    for (i, r) in rows.iter().enumerate() {
        let Some(app) = r.app_name.as_deref() else {
            continue;
        };
        if !is_typing(&r.event_type) {
            continue;
        }
        while next_edit < edits.len() && edit_start(&rows[edits[next_edit]]) <= r.timestamp {
            let e = edits[next_edit];
            if let Some(edit_app) = rows[e].app_name.as_deref() {
                open.entry(edit_app)
                    .or_default()
                    .insert((rows[e].timestamp, e));
            }
            next_edit += 1;
        }
        let Some(set) = open.get_mut(app) else {
            continue;
        };
        while set.first().is_some_and(|&(end, _)| end < r.timestamp) {
            set.pop_first();
        }
        let unbroken = |e: usize| {
            if e > i {
                next_break[i] > e
            } else {
                prev_break[i].is_none_or(|b| b < e)
            }
        };
        if let Some(&(_, e)) = set.iter().find(|&&(_, e)| unbroken(e)) {
            folded[i] = true;
            edit_counts[e] += 1;
        }
    }
    (folded, edit_counts)
}

fn is_labelled(r: &TimelineEventRow) -> bool {
    r.element_role.is_some() || r.element_name.is_some()
}

impl TimelineEntry {
    fn is_labelled(&self) -> bool {
        self.element_role.is_some() || self.element_name.is_some()
    }
}

/// The two stored halves of one Windows click: the hook's row (app, no
/// element) and the element lookup's row (element, no app), which reuses the
/// hook's timestamp. An instant's halves are paired only when it holds exactly
/// one of each and no privacy notice; anything else stays unpaired. Returns
/// each paired row's partner.
fn pair_click_halves(rows: &[TimelineEventRow]) -> Vec<Option<usize>> {
    let mut partner = vec![None; rows.len()];
    let mut from = 0;
    while from < rows.len() {
        let ts = rows[from].timestamp;
        let to = from + rows[from..].partition_point(|r| r.timestamp == ts);
        let instant = from..to;
        from = to;
        if rows[instant.clone()]
            .iter()
            .any(|r| r.event_type == "privacy_notice")
        {
            continue;
        }
        let only = |half: fn(&TimelineEventRow) -> bool| {
            let mut found = instant
                .clone()
                .filter(|&i| rows[i].event_type == "click" && half(&rows[i]));
            match (found.next(), found.next()) {
                (Some(i), None) => Some(i),
                _ => None,
            }
        };
        let hook = only(|r| r.app_name.is_some() && !is_labelled(r));
        let element = only(|r| r.app_name.is_none() && is_labelled(r));
        if let (Some(h), Some(e)) = (hook, element) {
            partner[h] = Some(e);
            partner[e] = Some(h);
        }
    }
    partner
}

/// Merge raw rows (ascending by timestamp) into entries in emission order,
/// each with the index of its anchor: the first stored row it is built from.
fn build_anchored(rows: &[TimelineEventRow]) -> Vec<(usize, TimelineEntry)> {
    let (folded, edit_counts) = fold_typing_into_edits(rows);
    let click_partner = pair_click_halves(rows);

    let mut out: Vec<(usize, TimelineEntry)> = Vec::new();
    // Index into `out` of the open run that later rows may extend.
    let mut open_click: Option<usize> = None;
    let mut open_typing: Option<usize> = None;
    let mut joined_focus: Option<usize> = None;

    for (i, r) in rows.iter().enumerate() {
        if folded[i] || joined_focus == Some(i) {
            continue;
        }
        match r.event_type.as_str() {
            "click" => {
                // A joined click is emitted at its first half; the second is
                // part of that entry and leaves every run as it is.
                let partner = click_partner[i];
                if partner.is_some_and(|p| p < i) {
                    continue;
                }
                open_typing = None;
                let (hook, element) = match partner {
                    Some(p) if r.app_name.is_some() => (r, &rows[p]),
                    Some(p) => (&rows[p], r),
                    None => (r, r),
                };
                if !is_labelled(element) && r.app_name.is_some() {
                    if let Some(c) = open_click {
                        let prev = &mut out[c].1;
                        if !prev.is_labelled() && prev.app == r.app_name {
                            prev.end = r.timestamp;
                            prev.count += 1;
                            continue;
                        }
                    }
                }
                let mut e = point(TimelineKind::Click, hook);
                e.title = None;
                e.text = None;
                e.element_role = element.element_role.clone();
                e.element_name = element.element_name.clone();
                out.push((i, e));
                open_click = Some(out.len() - 1);
            }
            "key" | "text" => {
                open_click = None;
                if let Some(t) = open_typing {
                    let prev = &mut out[t].1;
                    if r.app_name.is_some()
                        && prev.app == r.app_name
                        && r.timestamp - prev.end <= TYPING_MERGE_MAX_GAP
                    {
                        prev.end = r.timestamp;
                        prev.count += 1;
                        // Keep a title only while every merged row agrees.
                        if prev.title != r.window_title {
                            prev.title = None;
                        }
                        if let Some(s) = &r.text_content {
                            prev.text.get_or_insert_with(String::new).push_str(s);
                        }
                        continue;
                    }
                }
                out.push((i, point(TimelineKind::Typing, r)));
                open_typing = Some(out.len() - 1);
            }
            "text_edit" => {
                // Placed by its own start, but it ends click/typing runs so no
                // run spans an edit commit.
                open_click = None;
                open_typing = None;
                let mut e = point(TimelineKind::EnteredText, r);
                e.start = edit_start(r);
                e.count = edit_counts[i].max(1);
                out.push((i, e));
            }
            "app_switch" => {
                open_click = None;
                open_typing = None;
                let mut e = point(TimelineKind::AppSwitch, r);
                e.title = None;
                e.text = None;
                // Join the next emitted row when it is this switch's focus
                // event; a privacy notice in between prevents the join.
                let next = rows
                    .iter()
                    .enumerate()
                    .skip(i + 1)
                    .find(|(j, n)| !folded[*j] && n.event_type != "text_edit");
                if let Some((j, n)) = next {
                    if n.event_type == "window_focus"
                        && r.app_name.is_some()
                        && n.app_name == r.app_name
                        && n.timestamp - r.timestamp <= FOCUS_JOIN_MAX_GAP
                    {
                        e.title = n.window_title.clone();
                        e.end = n.timestamp;
                        joined_focus = Some(j);
                    }
                }
                out.push((i, e));
            }
            "window_focus" => {
                open_click = None;
                open_typing = None;
                // Kept even without a title: a withheld title stays visible
                // as a null title, never dropped and never filled in.
                let mut e = point(TimelineKind::WindowFocus, r);
                e.text = None;
                out.push((i, e));
            }
            "clipboard" => {
                open_click = None;
                open_typing = None;
                out.push((i, point(TimelineKind::Clipboard, r)));
            }
            "privacy_notice" => {
                open_click = None;
                open_typing = None;
                out.push((i, point(TimelineKind::PrivacyNotice, r)));
            }
            _ => {}
        }
    }
    out
}

fn by_start(anchored: Vec<(usize, TimelineEntry)>) -> Vec<TimelineEntry> {
    let mut entries: Vec<TimelineEntry> = anchored.into_iter().map(|(_, e)| e).collect();
    entries.sort_by_key(|e| e.start); // stable: ties keep stored order
    entries
}

/// Merge raw rows (ascending by timestamp) into entries ordered by `start`.
pub fn build_timeline(rows: &[TimelineEventRow]) -> Vec<TimelineEntry> {
    by_start(build_anchored(rows))
}

/// Build one page from a read.
///
/// * `rows`: every stored row from the cursor up to some instant, complete
///   instants only, ascending by `(timestamp, id)` (what
///   [`timeline_read_sql`] returns).
/// * `rest_from`: the first stored timestamp after `rows`, `None` if none.
/// * `limit`: maximum entries. It is exceeded only when the first instant of
///   the read alone yields more entries, which is returned whole so paging
///   always progresses.
///
/// When more than `limit` entries result, the page ends before the anchor
/// row's instant of the first entry left out, and is rebuilt from the rows
/// before it so a run reaching past the boundary is cut there, not repeated.
pub fn page_timeline(
    rows: &[TimelineEventRow],
    rest_from: Option<DateTime<Utc>>,
    limit: usize,
) -> TimelinePage {
    let limit = limit.max(1);
    let mut len = rows.len();
    let mut next_after = rest_from;
    loop {
        let consumed = &rows[..len];
        let built = build_anchored(consumed);
        if built.len() <= limit {
            return TimelinePage {
                entries: by_start(built),
                next_after,
            };
        }
        let boundary = rows[built[limit].0].timestamp;
        let cut = consumed.partition_point(|r| r.timestamp < boundary);
        if cut == 0 {
            // The first instant alone yields more than `limit` entries.
            let cut = consumed.partition_point(|r| r.timestamp <= boundary);
            if cut < len {
                next_after = Some(rows[cut].timestamp);
            }
            return TimelinePage {
                entries: build_timeline(&rows[..cut]),
                next_after,
            };
        }
        // Rebuilding a shorter prefix can only unfold keystrokes whose edit
        // was cut off, so repeat until the page fits.
        len = cut;
        next_after = Some(boundary);
    }
}

/// [`page_timeline`] over the rows of [`timeline_read_sql`].
pub(crate) fn page_timeline_read(read: Vec<TimelineReadRow>, limit: usize) -> TimelinePage {
    let rest_from = read.first().and_then(|r| r.rest_from);
    let rows: Vec<TimelineEventRow> = read.into_iter().map(|r| r.row).collect();
    page_timeline(&rows, rest_from, limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use TimelineKind as K;

    fn t(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(&format!("2026-03-01T{s}Z"))
            .unwrap()
            .with_timezone(&Utc)
    }

    fn row(ty: &str, ts: &str, app: Option<&str>) -> TimelineEventRow {
        TimelineEventRow {
            event_type: ty.into(),
            timestamp: t(ts),
            started_at: None,
            text_content: None,
            app_name: app.map(Into::into),
            window_title: None,
            element_role: None,
            element_name: None,
        }
    }

    /// A `text` row as the recorder stores it (key rows carry no text).
    fn typed(ts: &str, app: Option<&str>, s: &str) -> TimelineEventRow {
        let mut r = row("text", ts, app);
        r.text_content = Some(s.into());
        r
    }

    fn key(ts: &str, app: Option<&str>) -> TimelineEventRow {
        row("key", ts, app)
    }

    /// An `app_switch` row stores the app name in `text_content` too.
    fn switch(ts: &str, app: &str) -> TimelineEventRow {
        let mut r = row("app_switch", ts, Some(app));
        r.text_content = Some(app.into());
        r
    }

    /// A `window_focus` row stores the title, else the app, in `text_content`.
    fn focus(ts: &str, app: &str, title: Option<&str>) -> TimelineEventRow {
        let mut r = row("window_focus", ts, Some(app));
        r.window_title = title.map(Into::into);
        r.text_content = Some(title.unwrap_or(app).into());
        r
    }

    fn notice(ts: &str) -> TimelineEventRow {
        let mut r = row("privacy_notice", ts, None);
        r.text_content = Some(r#"{"state":"recording_paused"}"#.into());
        r
    }

    fn edit(ts: &str, started: &str, app: Option<&str>, after: &str) -> TimelineEventRow {
        let mut r = row("text_edit", ts, app);
        r.started_at = Some(t(started));
        r.text_content = Some(after.into());
        r
    }

    fn click(ts: &str, app: &str, role: Option<&str>, name: Option<&str>) -> TimelineEventRow {
        let mut r = row("click", ts, Some(app));
        r.element_role = role.map(Into::into);
        r.element_name = name.map(Into::into);
        r
    }

    fn kinds(e: &[TimelineEntry]) -> Vec<TimelineKind> {
        e.iter().map(|x| x.kind).collect()
    }

    /// Follow `next_after` over an uncapped read (every row at/after the
    /// cursor), checking that each page progresses. Returns every page.
    fn all_pages(rows: &[TimelineEventRow], limit: usize) -> Vec<TimelinePage> {
        let mut pages = Vec::new();
        let mut after: Option<DateTime<Utc>> = None;
        loop {
            let from = rows.partition_point(|r| after.is_some_and(|a| r.timestamp < a));
            let page = page_timeline(&rows[from..], None, limit);
            if let (Some(a), Some(n)) = (after, page.next_after) {
                assert!(n > a, "cursor must advance");
            }
            after = page.next_after;
            pages.push(page);
            if after.is_none() {
                return pages;
            }
            assert!(pages.len() <= rows.len() + 1, "paging must terminate");
        }
    }

    fn flat(pages: &[TimelinePage]) -> Vec<TimelineEntry> {
        pages.iter().flat_map(|p| p.entries.clone()).collect()
    }

    #[test]
    fn app_switch_joins_following_focus_in_same_app() {
        let rows = vec![
            switch("10:00:00", "term.exe"),
            focus("10:00:01", "term.exe", Some("X")),
        ];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].kind, K::AppSwitch);
        assert_eq!(e[0].app.as_deref(), Some("term.exe"));
        assert_eq!(e[0].title.as_deref(), Some("X"));
        assert_eq!(e[0].text, None);
        assert_eq!(e[0].end, t("10:00:01"));
    }

    #[test]
    fn focus_is_not_joined_across_app_late_null_app_or_notice() {
        let mut nullapp_focus = row("window_focus", "10:02:01", None);
        nullapp_focus.window_title = Some("nullapp".into());
        let rows = vec![
            switch("10:00:00", "a.exe"),
            focus("10:00:01", "b.exe", Some("B")),
            switch("10:01:00", "a.exe"),
            focus("10:01:03", "a.exe", Some("late")),
            row("app_switch", "10:02:00", None),
            nullapp_focus,
            switch("10:03:00", "a.exe"),
            notice("10:03:00"),
            focus("10:03:01", "a.exe", Some("after notice")),
        ];
        let e = build_timeline(&rows);
        let got: Vec<_> = e.iter().map(|x| (x.kind, x.title.as_deref())).collect();
        assert_eq!(
            got,
            vec![
                (K::AppSwitch, None),
                (K::WindowFocus, Some("B")),
                (K::AppSwitch, None),
                (K::WindowFocus, Some("late")),
                (K::AppSwitch, None),
                (K::WindowFocus, Some("nullapp")),
                (K::AppSwitch, None),
                (K::PrivacyNotice, None),
                (K::WindowFocus, Some("after notice")),
            ]
        );
        // An unjoined focus never borrows the app switch's app.
        assert_eq!(e[5].app, None);
    }

    #[test]
    fn titleless_standalone_focus_is_kept_with_null_title() {
        let rows = vec![
            switch("10:00:00", "a.exe"),
            focus("10:00:05", "b.exe", None),
            focus("10:00:06", "c.exe", None),
        ];
        let e = build_timeline(&rows);
        assert_eq!(
            kinds(&e),
            vec![K::AppSwitch, K::WindowFocus, K::WindowFocus]
        );
        assert_eq!(e[1].app.as_deref(), Some("b.exe"));
        assert_eq!(e[1].title, None);
        // The stored app-name fallback in text_content is not exposed.
        assert_eq!(e[1].text, None);
    }

    #[test]
    fn joined_titleless_focus_leaves_switch_title_null() {
        let rows = vec![
            switch("10:00:00", "a.exe"),
            focus("10:00:01", "a.exe", None),
        ];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 1);
        assert_eq!((e[0].kind, e[0].title.as_deref()), (K::AppSwitch, None));
    }

    #[test]
    fn clicks_keep_labels_and_collapse_only_unlabelled_runs() {
        let rows = vec![
            click("10:00:00", "a", Some("Button"), Some("Save")),
            click("10:00:01", "a", None, None),
            click("10:00:02", "a", None, None),
            click("10:00:03", "a", None, None),
            click("10:00:04", "b", None, None),
            click("10:00:05", "b", Some("Tab"), None),
        ];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 4);
        assert_eq!(e[0].element_name.as_deref(), Some("Save"));
        assert_eq!(
            (e[1].count, e[1].start, e[1].end),
            (3, t("10:00:01"), t("10:00:03"))
        );
        assert_eq!(e[2].app.as_deref(), Some("b"));
        assert_eq!(e[2].count, 1);
        assert_eq!(e[3].element_role.as_deref(), Some("Tab"));
        assert_eq!(e[3].element_name, None);
    }

    #[test]
    fn null_app_clicks_and_typing_never_merge() {
        let rows = vec![
            row("click", "10:00:00", None),
            row("click", "10:00:01", None),
            typed("10:00:02", None, "a"),
            typed("10:00:03", None, "b"),
            key("10:00:04", None),
        ];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 5);
        assert!(e.iter().all(|x| x.count == 1 && x.app.is_none()));
        assert_eq!(e[2].text.as_deref(), Some("a"));
        assert_eq!(e[3].text.as_deref(), Some("b"));
    }

    /// The element lookup's half of a click: element, no app.
    fn element_half(ts: &str, role: &str, name: &str) -> TimelineEventRow {
        let mut r = row("click", ts, None);
        r.element_role = Some(role.into());
        r.element_name = Some(name.into());
        r
    }

    #[test]
    fn the_two_halves_of_a_click_join_in_either_order() {
        let rows = vec![
            click("10:00:00", "a", None, None),
            key("10:00:00", Some("a")),
            element_half("10:00:00", "Button", "Save"),
            element_half("10:00:01", "Tab", "Home"),
            click("10:00:01", "b", None, None),
            // Joined, so it is not folded into the unlabelled run after it.
            click("10:00:02", "b", None, None),
        ];
        let e = build_timeline(&rows);
        let got: Vec<_> = e
            .iter()
            .map(|x| {
                (
                    x.kind,
                    x.start,
                    x.app.as_deref(),
                    x.element_name.as_deref(),
                    x.count,
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                (K::Click, t("10:00:00"), Some("a"), Some("Save"), 1),
                (K::Typing, t("10:00:00"), Some("a"), None, 1),
                (K::Click, t("10:00:01"), Some("b"), Some("Home"), 1),
                (K::Click, t("10:00:02"), Some("b"), None, 1),
            ]
        );
        assert_eq!(e[0].element_role.as_deref(), Some("Button"));
        assert_eq!(e[2].element_role.as_deref(), Some("Tab"));
    }

    #[test]
    fn click_halves_stay_apart_unless_the_instant_is_unambiguous() {
        let rows = vec![
            // Different instants.
            click("10:00:00", "a", None, None),
            element_half("10:00:01", "Button", "Late"),
            // Two hook halves at one instant.
            click("10:00:02", "a", None, None),
            click("10:00:02", "b", None, None),
            element_half("10:00:02", "Button", "Which"),
            // A privacy notice at the instant.
            click("10:00:03", "a", None, None),
            notice("10:00:03"),
            element_half("10:00:03", "Button", "Paused"),
            // A hook half that already has an element.
            click("10:00:04", "a", Some("Edit"), Some("Focused")),
            element_half("10:00:04", "Button", "Point"),
        ];
        let e = build_timeline(&rows);
        let got: Vec<_> = e
            .iter()
            .map(|x| (x.kind, x.app.as_deref(), x.element_name.as_deref()))
            .collect();
        assert_eq!(
            got,
            vec![
                (K::Click, Some("a"), None),
                (K::Click, None, Some("Late")),
                (K::Click, Some("a"), None),
                (K::Click, Some("b"), None),
                (K::Click, None, Some("Which")),
                (K::Click, Some("a"), None),
                (K::PrivacyNotice, None, None),
                (K::Click, None, Some("Paused")),
                (K::Click, Some("a"), Some("Focused")),
                (K::Click, None, Some("Point")),
            ]
        );
    }

    #[test]
    fn a_joined_clicks_second_half_does_not_break_a_typing_run() {
        let rows = vec![
            click("10:00:00", "a", None, None),
            key("10:00:00", Some("a")),
            element_half("10:00:00", "Button", "Save"),
            key("10:00:05", Some("a")),
        ];
        let e = build_timeline(&rows);
        let got: Vec<_> = e.iter().map(|x| (x.kind, x.count)).collect();
        assert_eq!(got, vec![(K::Click, 1), (K::Typing, 2)]);
    }

    #[test]
    fn click_halves_join_on_role_alone_but_not_with_two_element_halves() {
        let mut role_only = element_half("10:00:01", "Button", "");
        role_only.element_name = None;
        let rows = vec![
            // An unlabelled run before a joined click is not extended by it.
            click("10:00:00", "a", None, None),
            click("10:00:01", "a", None, None),
            role_only,
            // One hook half and two element halves at one instant.
            click("10:00:02", "a", None, None),
            element_half("10:00:02", "Button", "One"),
            element_half("10:00:02", "Button", "Two"),
        ];
        let e = build_timeline(&rows);
        let got: Vec<_> = e
            .iter()
            .map(|x| {
                (
                    x.app.as_deref(),
                    x.element_role.as_deref(),
                    x.element_name.as_deref(),
                    x.count,
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                (Some("a"), None, None, 1),
                (Some("a"), Some("Button"), None, 1),
                (Some("a"), None, None, 1),
                (None, Some("Button"), Some("One"), 1),
                (None, Some("Button"), Some("Two"), 1),
            ]
        );
    }

    #[test]
    fn joined_click_halves_page_as_one_entry() {
        let rows = vec![
            click("10:00:00", "a", None, None),
            element_half("10:00:00", "Button", "One"),
            element_half("10:00:01", "Button", "Two"),
            click("10:00:01", "a", None, None),
            click("10:00:02", "a", None, None),
            element_half("10:00:02", "Button", "Three"),
        ];
        let pages = all_pages(&rows, 1);
        assert!(pages.iter().all(|p| p.entries.len() == 1));
        assert_eq!(flat(&pages), build_timeline(&rows));
        assert_eq!(flat(&pages).len(), 3);
    }

    #[test]
    fn null_app_row_breaks_a_same_app_run() {
        let rows = vec![
            typed("10:00:00", Some("a"), "x"),
            typed("10:00:01", None, "n"),
            typed("10:00:02", Some("a"), "y"),
        ];
        let e = build_timeline(&rows);
        let texts: Vec<_> = e.iter().map(|x| x.text.as_deref()).collect();
        assert_eq!(texts, vec![Some("x"), Some("n"), Some("y")]);
    }

    #[test]
    fn move_and_scroll_do_not_appear_and_do_not_break_runs() {
        let rows = vec![
            row("move", "10:00:00", Some("a")),
            click("10:00:01", "a", None, None),
            row("scroll", "10:00:02", Some("a")),
            click("10:00:03", "a", None, None),
        ];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].count, 2);
    }

    #[test]
    fn text_edit_is_a_range_and_folds_same_app_typing() {
        let rows = vec![
            key("10:00:03", Some("a")),
            typed("10:00:03", Some("a"), "hel"),
            key("10:00:05", Some("a")),
            typed("10:00:06", Some("b"), "other app"),
            edit("10:00:10", "10:00:02", Some("a"), "hello world"),
            typed("10:00:11", Some("a"), "after"),
        ];
        let e = build_timeline(&rows);
        assert_eq!(kinds(&e), vec![K::EnteredText, K::Typing, K::Typing]);
        assert_eq!((e[0].start, e[0].end), (t("10:00:02"), t("10:00:10")));
        assert_eq!(e[0].text.as_deref(), Some("hello world"));
        assert_eq!(e[0].count, 3);
        assert_eq!(e[1].text.as_deref(), Some("other app"));
        assert_eq!(e[2].text.as_deref(), Some("after"));
    }

    #[test]
    fn row_cap_grows_with_the_limit_up_to_the_maximum() {
        assert_eq!(timeline_row_cap(0), 1);
        assert_eq!(timeline_row_cap(200), 3_200);
        assert_eq!(timeline_row_cap(1_000), 16_000);
        assert_eq!(timeline_row_cap(usize::MAX), TIMELINE_MAX_RAW_ROWS);
    }

    #[test]
    fn overlapping_edits_fold_into_the_earliest_ending_one() {
        let rows = vec![
            typed("10:00:03", Some("a"), "x"),
            edit("10:00:04", "10:00:01", Some("a"), "first"),
            typed("10:00:05", Some("a"), "y"),
            edit("10:00:09", "10:00:00", Some("a"), "second"),
        ];
        let e = build_timeline(&rows);
        assert_eq!(kinds(&e), vec![K::EnteredText, K::EnteredText]);
        assert_eq!((e[0].text.as_deref(), e[0].count), (Some("second"), 1));
        assert_eq!((e[1].text.as_deref(), e[1].count), (Some("first"), 1));
    }

    #[test]
    fn fold_never_crosses_a_privacy_notice_or_null_app_row() {
        let rows = vec![
            typed("10:00:01", Some("a"), "before notice"),
            notice("10:00:02"),
            typed("10:00:03", Some("a"), "before null"),
            typed("10:00:04", None, "withheld app"),
            typed("10:00:05", Some("a"), "inside"),
            edit("10:00:06", "10:00:00", Some("a"), "edited"),
        ];
        let e = build_timeline(&rows);
        let got: Vec<_> = e.iter().map(|x| (x.kind, x.text.as_deref())).collect();
        assert_eq!(
            got,
            vec![
                (K::EnteredText, Some("edited")),
                (K::Typing, Some("before notice")),
                (K::PrivacyNotice, Some(r#"{"state":"recording_paused"}"#)),
                (K::Typing, Some("before null")),
                (K::Typing, Some("withheld app")),
            ]
        );
        assert_eq!(e[0].count, 1);
    }

    #[test]
    fn edit_without_started_at_is_instant_and_null_app_typing_not_folded() {
        let rows = vec![
            typed("10:00:09", None, "n"),
            typed("10:00:10", None, "old edit"),
        ];
        let mut rows = rows;
        rows[1].event_type = "text_edit".into();
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].start, e[1].end);
        assert_eq!(e[1].count, 1);
    }

    #[test]
    fn text_edit_breaks_typing_and_click_runs() {
        let rows = vec![
            typed("10:00:00", Some("a"), "x"),
            edit("10:00:01", "10:00:01", None, "e"),
            typed("10:00:02", Some("a"), "y"),
            click("10:00:03", "a", None, None),
            edit("10:00:04", "10:00:04", Some("b"), "f"),
            click("10:00:05", "a", None, None),
        ];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 6);
        assert!(e.iter().all(|x| x.count == 1));
    }

    #[test]
    fn leftover_typing_merges_by_app_and_gap() {
        let rows = vec![
            typed("10:00:00", Some("a"), "ab"),
            key("10:00:00", Some("a")),
            typed("10:00:03", Some("a"), "c"),
            typed("10:00:29", Some("a"), "d"),
            typed("10:01:00", Some("a"), "far"),
            typed("10:01:01", Some("b"), "bb"),
            click("10:01:02", "b", None, None),
            typed("10:01:03", Some("b"), "after click"),
        ];
        let e = build_timeline(&rows);
        let texts: Vec<_> = e.iter().map(|x| x.text.as_deref().unwrap_or("-")).collect();
        assert_eq!(texts, vec!["abcd", "far", "bb", "-", "after click"]);
        assert_eq!(e[0].count, 4);
        assert_eq!(e[0].end, t("10:00:29"));
    }

    #[test]
    fn key_only_typing_has_no_text() {
        let rows = vec![key("10:00:00", Some("a")), key("10:00:01", Some("a"))];
        let e = build_timeline(&rows);
        assert_eq!(e.len(), 1);
        assert_eq!(
            (e[0].kind, e[0].count, e[0].text.as_deref()),
            (K::Typing, 2, None)
        );
    }

    #[test]
    fn clipboard_and_privacy_notice_are_single_entries() {
        let mut clip = typed("10:00:00", Some("a"), "copied");
        clip.event_type = "clipboard".into();
        clip.window_title = Some("T".into());
        let rows = vec![clip, notice("10:00:01")];
        let e = build_timeline(&rows);
        assert_eq!(e[0].kind, K::Clipboard);
        assert_eq!(e[0].title.as_deref(), Some("T"));
        assert_eq!(e[0].text.as_deref(), Some("copied"));
        assert_eq!(e[1].kind, K::PrivacyNotice);
        assert_eq!(e[1].app, None);
    }

    #[test]
    fn entries_are_ordered_by_start() {
        let rows = vec![
            click("10:00:05", "b", None, None),
            edit("10:00:10", "10:00:01", Some("a"), "e"),
        ];
        let e = build_timeline(&rows);
        assert_eq!(kinds(&e), vec![K::EnteredText, K::Click]);
    }

    #[test]
    fn kind_serializes_snake_case() {
        let s = serde_json::to_string(&K::EnteredText).unwrap();
        assert_eq!(s, r#""entered_text""#);
    }

    fn clicks(n: u32) -> Vec<TimelineEventRow> {
        // Alternating apps defeat collapsing, so n entries result.
        (0..n)
            .map(|i| {
                click(
                    &format!("10:00:{i:02}"),
                    if i % 2 == 0 { "a" } else { "b" },
                    None,
                    None,
                )
            })
            .collect()
    }

    #[test]
    fn paging_limit_and_row_cursor() {
        let rows = clicks(5);
        let p = page_timeline(&rows, None, 2);
        assert_eq!(p.entries.len(), 2);
        assert_eq!(p.next_after, Some(t("10:00:02")));
        let p2 = page_timeline(&rows[2..], None, 10);
        assert_eq!(p2.entries.len(), 3);
        assert_eq!(p2.next_after, None);
        assert_eq!(p2.entries[0].start, t("10:00:02"));
        // A complete page of a capped read continues at `rest_from`.
        let p3 = page_timeline(&rows, Some(t("10:00:09")), 10);
        assert_eq!((p3.entries.len(), p3.next_after), (5, Some(t("10:00:09"))));
        assert_eq!(page_timeline(&[], None, 10).next_after, None);
    }

    #[test]
    fn paging_never_cuts_inside_a_tie_and_never_loops() {
        let rows = vec![
            click("10:00:00", "a", None, None),
            notice("10:00:01"),
            notice("10:00:01"),
            click("10:00:01", "b", None, None),
            click("10:00:02", "a", None, None),
        ];
        for limit in 1..=6 {
            let pages = all_pages(&rows, limit);
            let got = flat(&pages);
            assert_eq!(
                kinds(&got),
                vec![
                    K::Click,
                    K::PrivacyNotice,
                    K::PrivacyNotice,
                    K::Click,
                    K::Click
                ],
                "limit {limit}"
            );
        }
        // limit 1: the tied instant is returned whole rather than looping.
        let pages = all_pages(&rows, 1);
        let sizes: Vec<_> = pages.iter().map(|p| p.entries.len()).collect();
        assert_eq!(sizes, vec![1, 3, 1]);
    }

    #[test]
    fn paging_keeps_an_edit_that_started_before_the_cursor() {
        let mut rows = clicks(3);
        rows.push(edit("10:00:03", "09:59:30", Some("c"), "long edit"));
        let pages = all_pages(&rows, 2);
        let got = flat(&pages);
        assert_eq!(got.len(), 4);
        let edits: Vec<_> = got.iter().filter(|e| e.kind == K::EnteredText).collect();
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].start, t("09:59:30"));
    }

    #[test]
    fn paging_never_reemits_a_straddling_run() {
        // A typing run followed by a null-app edit that started inside it.
        let rows = vec![
            typed("10:00:00", Some("a"), "a"),
            typed("10:00:02", Some("a"), "b"),
            typed("10:00:04", Some("a"), "c"),
            edit("10:00:30", "10:00:01", None, "e"),
        ];
        let pages = all_pages(&rows, 1);
        let got = flat(&pages);
        let texts: Vec<_> = got.iter().map(|x| x.text.as_deref()).collect();
        assert_eq!(texts, vec![Some("abc"), Some("e")]);

        // Unlabelled clicks: one run, never re-counted on a later page.
        let mut rows: Vec<_> = (0..4)
            .map(|i| click(&format!("10:00:0{i}"), "a", None, None))
            .collect();
        rows.push(click("10:00:05", "b", Some("Button"), None));
        let got = flat(&all_pages(&rows, 1));
        let counts: Vec<_> = got.iter().map(|x| x.count).collect();
        assert_eq!(counts, vec![4, 1]);
    }

    #[test]
    fn paging_splits_switch_and_focus_without_repeating_either() {
        let rows = vec![
            switch("10:00:00", "a"),
            edit("10:00:00.500", "10:00:00.100", Some("z"), "flushed"),
            focus("10:00:01", "a", Some("Doc")),
        ];
        // One page: the edit does not prevent the join.
        let e = page_timeline(&rows, None, 10).entries;
        assert_eq!(kinds(&e), vec![K::AppSwitch, K::EnteredText]);
        assert_eq!(e[0].title.as_deref(), Some("Doc"));
        // limit 1: the pair is split at the boundary; nothing repeats.
        let got = flat(&all_pages(&rows, 1));
        let got: Vec<_> = got.iter().map(|x| (x.kind, x.title.as_deref())).collect();
        assert_eq!(
            got,
            vec![
                (K::AppSwitch, None),
                (K::EnteredText, None),
                (K::WindowFocus, Some("Doc")),
            ]
        );
    }

    #[test]
    fn paging_respects_limit_when_cutting_unfolds_keystrokes() {
        let rows = vec![
            click("10:00:00", "b", None, None),
            typed("10:00:01", Some("a"), "x"),
            typed("10:00:02", Some("a"), "y"),
            click("10:00:05", "c", None, None),
            edit("10:00:10", "10:00:00.500", Some("a"), "xy!"),
        ];
        let pages = all_pages(&rows, 1);
        assert!(pages.iter().all(|p| p.entries.len() <= 1));
        let got = flat(&pages);
        let got: Vec<_> = got.iter().map(|x| (x.kind, x.text.as_deref())).collect();
        assert_eq!(
            got,
            vec![
                (K::Click, None),
                (K::Typing, Some("xy")),
                (K::Click, None),
                (K::EnteredText, Some("xy!")),
            ]
        );
    }

    #[test]
    fn edit_folding_rows_before_the_page_start_counts_only_its_page() {
        // The typing rows were consumed by an earlier page; the edit keeps
        // its own start and counts only itself.
        let rows = vec![edit("10:00:10", "10:00:00", Some("a"), "done")];
        let p = page_timeline(&rows, None, 10);
        assert_eq!((p.entries[0].start, p.entries[0].count), (t("10:00:00"), 1));
    }
}
