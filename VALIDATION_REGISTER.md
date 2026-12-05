# ScreenWise validation and issue register

Updated 2026-12-06. **Partial validation, not a completed privacy/firewall certification.**

> [!WARNING]
> **No privacy or security guarantees.** These bounded results do not establish
> that the system or code is safe for confidential use. The maintainer and
> Digiwise make no such assurance; see the [README notice](README.md).

This sanitized public summary preserves the scope and unresolved issues. Raw
captures, logs, stores, machine identities and owner interaction records are
private. Historical authored notes are preserved locally under ignored `.local/`.

## Keyboard, input and storage changes (2026-10-24 to 2026-12-02)

Sanitized summary of what each commit message states as its validation: unit and
integration tests, `release-local` builds, reviews and, where stated, use in the
maintainer's local deployment. No controlled live trial was run, nothing here is
a release-profile or general performance claim, and none of it establishes that
a protection works.

| ID | Current state / next check |
|---|---|
| SW-V49 | **Admission change; tests, reviews and local deployment only:** keyboard relaxation B (`4cf21f017`, 2026-10-25; its message records no validation) keeps buffered text across a UIA focus event proven to come from another process's Window control, subject to the existing same-field re-verification; the classification runs whenever keyboard text is captured, and degraded classification keeps events strong. Probe calls may wait for the remainder of the 250 ms probe budget, with per-process pacing (`7c7d3b338`, 2026-10-29: screenpipe-a11y unit tests, design and code review, `release-local` DesktopBuild, deployed locally; live effect not measured). A probe skipped only for pacing keeps the last decision for its normal age, and that age is 125 ms (was 75 ms) (`d6f4237eb`, 2026-11-11: tests pin both, reviewed before deploy), widening exposure to same-HWND focus moves with a late focus event and to in-place IsPassword flips. Golden tests (`f2e65ed41`) pin the admission decisions. **Not validated:** keystroke-loss reduction and target-application slowdown are unmeasured; native focus is sampled after the focus event and could miss a change and change back (see [capture decision metadata](docs/CAPTURE_PRIVACY.md)). |
| SW-V50 | **Opt-in diagnostic, deployed locally:** keystroke drop alerts (`d231dc118`, 2026-10-28), off unless started with the drop-alert switch (`-DropAlerts` in the deployment scripts). With a key count above 0 (default 0, at most 32) the first lost keys appear in the notification text, which Windows keeps in notification history and screen capture can record. Validation stated: screenpipe-a11y lib 339 and deployment checks 169 passed, `release-local` DesktopBuild, review, deployed with alerts on. The first deployed run recorded six alerts as `shown` and none displayed; startup now registers an AppUserModelID under HKCU, which persists (`91828a631`: 2 desktop tests, deployed; "a toast actually appearing is not yet observed"; `d2439d725`: a fixed-text test toast under the registered ID was accepted by Windows). Alerts now wait for an input pause (`6a89c21ed`, no validation recorded). `shown` means handed to Windows, not proof that a banner appeared. |
| SW-V51 | **Partly validated:** credential-file window exclusion, context-gated prefixless-token detection and the owner-run `screenpipe privacy rescreen` (`eea0113d5`, 2026-10-24: capture-policy, redact, db, a11y, screen, config and engine suites, `release-local` desktop build, deployed locally, seven review rounds; the message states live behaviour such as the over-blocking rate is "not a validated or release-profile claim"). `57cc9c45d` judges separator-joined runs piece by piece (a 14,031-line synthetic false-positive corpus with no hits; some grouped token shapes are detected less often, accepted by the owner, see [content screening](docs/CONTENT_SCREENING.md)). Rescreen is tested only on synthetic databases; stored pixels in video chunks shared with kept frames and old text in SQLite free pages, unmerged FTS segments and the WAL can retain removed content. |
| SW-V52 | **Partly validated:** since `1c98c8f06` (2026-11-17) every input event the recorder stores is content-screened at write time when content screening is enabled (the default), using the input-event decision shared with `privacy rescreen`; tested with the a11y, db, redact, engine and app suites on `release-local`. Windows input events carry no URL, so SW-R01 (URL exclusions for stored input) remains open. |
| SW-V53 | **Opt-in, not live-validated:** entered-text capture (`enteredTextCapture`, off by default; `1c98c8f06` to `f4a8c01ee`, 2026-11-17 to 2026-12-01) stores before/after text of the focused field, so "before" can hold text the user deleted. Commits record focused suites, `release-local` builds and reviews. Phase 1 is Windows only; see [entered-text capture](docs/ENTERED_TEXT_CAPTURE.md) for limits. Enabling it on a live install is an owner privacy decision. |
| SW-V54 | **Storage behaviour change, deployed locally:** OCR elements are now built from `ocr_text` when read, and a background task deletes previously stored OCR element rows in resumable batches (`maintenance_progress`) (`ecf90bd14`, 2026-11-13: screenpipe-db 351 tests and engine rescreen tests, `release-local` CLI and desktop builds, deployed). `/elements` returns 400 without `start_time` or `frame_id` when OCR elements could be returned. Raw SQL on `elements` no longer sees OCR rows. |
| SW-V55 | **Partly validated, `release-local` on one large store:** all of an API request's statements share one 25 s deadline and `/search` has a 30 s timeout with bounded concurrency (503 with Retry-After) (`ddefa5080`, `36e3c49f0`, 2026-11-12/13: screenpipe-db and engine search tests). Live: two unranged text searches returned 408 after about 26.5 s while a bounded search answered at once; a 30-day `/elements` request returned 408 at 25.06 s. Unranged or long-range requests can therefore fail rather than return partial results. |
| SW-V56 | **Tests and local deployment only:** `GET /activity/timeline` (merged, paged activity; `10c372996`, 2026-11-25: screenpipe-db timeline 28 and engine activity 53 passed, `release-local` build deployed and checked for an empty range, a missing token and a reversed range) with typing merged across gaps up to 30 s (`9e27f89fd`). The click/element join (`9737ef9ed`, 2026-12-02) records no validation; rows stored by earlier builds lack the clicked-window check. The loopback activity-feed developer tool (`ef7cb9e5c`) was checked live against a local deployment and has no automated tests. No independent consumer validation. |
| SW-V57 | **Fixed, checked live once:** `-RegisterStartup` no longer fails on first registration or deletes other HKCU Run values (`9fcd41eef`, 2026-12-01; the Run key kept its other values and gained only its own). |
| SW-V58 | **Notice visibility change, tests and local deployment only:** capture-diagnostic notices are debounced (`1e5c18f62`, `9e27f89fd`, `5ee24d037`, 2026-11-27/28: screenpipe-config and engine notice tests, `release-local` desktop builds deployed, reviews). Sub-second input suppressions and single-frame withheld frames no longer get their own notice, and a partial-redaction interval closes only after 60 s without a redacted frame, so history can report a redaction or suppression longer than it lasted; see [the event-flap limits](docs/CAPTURE_EVENT_FLAP_FIX.md). Admission is unchanged by these commits. |

## Resource measurement and settings preparation (2026-10-18)

The [measurement guide](docs/RESOURCE_MEASUREMENTS.md) records the opt-in external
CPU/RAM sampler, working-set/private-commit interpretation, process-identity and
missing-sample limits, source/artifact provenance, and outstanding live checks.
No application performance benchmark, recording or deployment was run.

The owner selected all-monitors/off desktop screen settings (SW-R03), simple
on/off scheduling (SW-R02), and retaining keyboard/clipboard history. Legacy
selective monitor settings become screen-off. Active legacy source-specific
schedule windows block recording until explicitly converted, including overlaps;
time edits do not convert them. New Always On windows cover the final minute
(SW-R14); saved hours remain unchanged. Existing source/privacy gates still apply.

Both input UIA workers now release their COM interfaces before apartment teardown
using a thread-bound scope guard. This fixes a concrete cleanup defect but does
not attribute the heap-corruption incident, bound provider work or close SW-R20.
SW-R01 (URL exclusions for stored input), SW-R19 and SW-R20 remain open.

Final configuration tests: **67 passed**. Accessibility: **289 passed, 23 live
ignored**, including normal/nested/failed/panic COM cleanup. Settings: **16
passed**; the 16-page frontend export and type validation passed, with the
existing unpdf import.meta warning. The external sampler's synthetic math,
PID-reuse/ancestry, counter, evidence-overwrite and process-start checks passed.
Earlier preparation also passed 11 monitor tests. Final simple-schedule tests
passed **5**, native binding consistency passed **1**, and native desktop scope
passed **1**. The requested desktop **release** build passed in **8m31s**, reusing
all 1,080 external artifacts; [artifact and build details](BUILD_NOTES.md) include
the recovered sandbox archive-rename failure. Both Rust lockfiles remain unchanged.

### Review follow-up (2026-10-18)

A review of `595e68bf8` led to these owner-directed corrections:

- **Visible migrations.** A generic main-window notice list now shows banners
  until dismissed. The screen-scope migration records a fixed pending notice in
  both native and renderer normalization whenever it turns enabled screen
  recording off, including the former mid/low-tier primary-display default,
  which stored settings cannot distinguish from a user choice. Nothing is
  re-enabled automatically.
- **Schedule windows.** The editor no longer saves a window ending at or before
  its start (for example overnight); saved ones, including legacy `00:00` ends,
  are flagged and not converted. While scheduling is enabled, a main-window
  banner lists blocking windows (invalid or legacy-mode) until dismissed, keyed
  by a content-free hash so a new blocking configuration is shown again.
- **COM guard tests.** The apartment helper ignores Windows' implicit-MTA report,
  removing a dependence on parallel test scheduling. The drop-order test was
  renamed to its actual scope; worker declaration order is protected by comments.
- **Test isolation.** Engine tests that change the global schedule pause share
  one lock. Dead monitor-selection filters were removed from the desktop health
  check and home page; the CLI startup table no longer lists every monitor for
  an empty selection without `use_all_monitors`.
- **Resource sampler.** Candidates are identity-checked by start time before any
  CPU/memory counter is read, so a reused root or stale parent PID cannot add an
  unrelated process's counters.

Validation: renderer **680 passed** (65 files; 27 in the notice, schedule and
settings files) and TypeScript checking passed. Configuration **67 passed**
when run serially; two parallel runs failed different, unchanged
`live_capture_status`, `capture_diagnostics` and `audio_privacy` tests that
mutate process-global state without a shared lock (pre-existing). A follow-up
commit gave those tests one crate-wide, poison-tolerant test lock; three
consecutive parallel runs then passed **67**. Accessibility **289 passed, 23 live ignored**;
engine library **642 passed, 2 ignored**; CLI binary target **1 passed**;
desktop store **12 passed**; native binding consistency passed. The sampler's
compile, synthetic, integration and overwrite-refusal self-tests passed. The
frontend export passed with the existing `unpdf` warning, and the desktop
**release** build is recorded in [the build notes](BUILD_NOTES.md). No recording,
deployment or live UI validation was run; both Rust lockfiles are unchanged.

Latest owner-reported deployment: [14:46 on 2026-10-13](docs/CONSUMER_REPORT_20261013.md), followed by renewed keyboard capture but continued Screen/OCR loss. The earlier [accessibility/privacy deployment](docs/CAPTURE_PRIVACY.md#accessibility-retrieval-versus-privacy-verification-2026-10-13), including [timeout-setting and native error classification corrections](docs/CAPTURE_PRIVACY.md#deployed-timeout-diagnosis-2026-10-13), was independently verified against its GUI and recorder hashes. The [budget-regression investigation](docs/UIA_CAPTURE_REGRESSION_20261013.md) records that earlier report and source defects. Useful live Screen/OCR coverage remains unresolved. Earlier hashes below belong to their historical candidates.

Earlier comparison candidate: [privacy-only comparison and targeted failure diagnostics](docs/UIA_PRIVACY_ONLY_COMPARISON.md).
It adds an opt-in startup selector without changing normal-mode admission.
Failure stage costs, retry causes, budget checkpoints and native timeout counts
are separated by verified process in authenticated local metrics. The preceding
raw-only/Value candidate was owner-deployed; its initial numeric results motivate
this comparison but are not a matched workload benchmark. No new deployment or
capture session is included in source delivery. Validation is recorded in the
comparison handoff; live recovery and SW-R18 remain unresolved.
Combined source passed final Astra review before the desktop-only release-local
build (4m52s; all 1,080 external artifacts reused). Accessibility 280, capture 45,
mode two, endpoint one and collector 11 tests passed, plus 125 synthetic
deployment-script checks. Twenty-three live accessibility tests stayed ignored.
The [timing diagnostic guide](docs/UIA_TIMING_TRIAL.md) describes interpretation and validation
limits. The 2026-10-15 documentation/comment update adds no runtime validation.
Live diagnostic usefulness/overhead, cached COM/provider events, capture recovery
and the 70%-within-half-budget target remain unverified.

Preceding candidate: [raw-only rule evaluation, partial Value evidence and local
process metrics](docs/UIA_SINGLE_CACHE_HANDOFF.md#raw-only-rule-evaluation-follow-up),
following [fresh single-hierarchy UIA](docs/UIA_SINGLE_CACHE_HANDOFF.md),
following the [Windows admission/text split](docs/UIA_ADMISSION_TEXT_SPLIT.md)
and evidence-rejection diagnostics. Owner-run Access probes support investigating
the acquisition change, not a production privacy/performance conclusion. The
follow-up comparison has not been deployed by the agent. Historical hashes
identify their historical artifacts.

Final combined source passed Astra review before the desktop-only release-local
build. Accessibility tests: 278 passed, 23 live ignored. Capture admission:
58 passed. Bounded metrics endpoint: one passed. RootFmt, diff and lockfile checks
passed; build passed in 10m41s with all 1,080 external artifacts reused. The owner
explicitly accepts that unknown individual Value evidence can conceal a blocker;
known blockers and independent traversal/bounds/deadline/focus/revision gates
remain. Raw depth is capped at 128, projected/policy depth at the configured
limit up to 35, and nodes at 5,000. No new deployment, capture trial or CLI build.
Full cached-decoder integration, provider event delivery, input focus recovery
and the 70%-within-half-budget target remain unresolved. SW-R18 remains open.

Source-review history and remaining findings: [system-wide source review and owner priorities](#system-wide-source-review-and-owner-priorities-2026-10-09).
Plain-language summary of open privacy-relevant entries: [privacy and security issues](docs/PRIVACY_SECURITY_ISSUES.md).

## Privacy issues review additions (2026-10-17)

Recorded from the [privacy and security issues](docs/PRIVACY_SECURITY_ISSUES.md)
review at `68a1be820`. Source and aggregate diagnostics only; no new capture or
captured-content review.

**SW-R19 — Open: UIA requests load the target application.** A privacy walk asks
the target for its whole tree in one cached request, built on the target's UI
thread. Abandoning the request at ScreenWise's deadline does not stop that work.
On 2026-10-16 repeated timed-out walks and keystroke focus probes coincided with
one desktop application becoming slow. Per-window backoff for walks and probes,
and not restarting walks on Name/Value changes, now limit repetition; a single
request remains unbounded. Follow-up: fetch in bounded steps with a per-request
node budget, and measure target responsiveness during a controlled trial.
Sources: [bulk acquisition](crates/screenpipe-a11y/src/tree/windows_bulk.rs),
[UIA backoff](crates/screenpipe-a11y/src/uia_breaker.rs).

**SW-R20 — Open: Unexplained heap-corruption crash.** A deployed build exited on
2026-10-16 with exception `0xc0000374` in `ntdll.dll` after about an hour of
normal capture; the only ScreenWise crash in the preceding 14 days. Dump analysis
(2026-10-17, WinDbg; stacks, exception record and module list only, no memory
contents): the heap failure was detected while `uiautomationcore.dll`'s own I/O
thread freed memory handling incoming provider data
(`ChannelBasedClientConnection::OnData` →
`SetSupportedRemoteOperationOpcodes`). No ScreenWise frame was on that stack.
Three ScreenWise workers were concurrently inside UIA `UiaNode_Find` waiting to
open provider connections, and another thread was destroying a connection. This
fits a UI Automation race between connection teardown and data delivery under
concurrent walks, but one dump cannot attribute it, and earlier corruption by
ScreenWise is not excluded. Serialising walks process-wide was considered and
deferred by the owner: it would lengthen queues and could add timeouts.
Full-dump follow-up (owner-authorised for one session): WinDbg buckets it as
`BlockNotBusy_DOUBLE_FREE`; the three waiting threads were all in ScreenWise's
browser URL lookup (`FindFirst` from the desktop root), one per monitor, and the
connection being destroyed followed a `0x80131505` (.NET timeout) on a keystroke
focus probe. Mitigated by the SW-R21 repair and the per-process walk lease below;
open until it does not recur in use.

**Repairs 2026-10-17 (focused synthetic tests; no live or hardware validation):**
- **SW-R05:** frame images are served `private, no-store`; the database row is
  read before any cached copy, and a cached extracted copy is reused only while
  its source chunk exists. Extracted copies are deleted when their entry expires
  or is displaced, after PII-redacted and OCR use, on manual deletion, eviction
  and background retention, and at startup. Tests: frame routes 4 passed.
- **SW-R09:** the delayed audio start is owned by the capture session; stop
  cancels it during the delay or joins a start in progress (10 s bound) before
  stopping audio. Tests: capture session 3 passed.
- **SW-R10:** chat deletion propagates file-removal failures; the sidebar and chat
  panel keep the chat and report the failure, and bulk deletion's existing
  failure report now triggers. Tests: chat storage and save race 24 passed;
  `tsc --noEmit` passed.
- **SW-R21 (new, P1): the Windows browser URL lookup contacted other apps.**
  Inherited code (Screenpipe PR #1489) searched the desktop root's subtree for
  the browser's process, visiting every window stacked above it with its tree,
  excluded apps included, and ran once per monitor at the same time. It now
  opens only the foreground window, checks its process, and searches inside it
  (which also stops it reading another window's address bar). Tests:
  browser utils 15 passed.
- **Per-process walk lease (SW-R19/SW-R20 mitigation):** one walk per target
  process, reserved after the native capture plan and before the screenshot, and held through the walk; a busy target defers the capture before any pixels are taken (the walker's own busy check remains for a foreground that changed in between). A deferred capture stores nothing and
  is retried with a fresh screenshot once that walk ends, within 1 s of its
  first request; triggers that arrive meanwhile merge (user actions over visual
  change over idle, ties to the newer, all correlation ids kept). Timer-driven
  visual checks and idle captures are offset 250 ms per monitor and keep that
  offset after shared captures. `/vision/uia-metrics` reports `walk_lease`
  deferred/retried/expired counts. Tests: event-driven capture 91, health 9,
  breaker 5 passed.
- **Quick provider errors no longer open the UIA backoff** (owner decision,
  2026-10-17): a provider error returned in under 250 ms records nothing; slow
  provider errors and work limits still count. In use, 16 quick Notepad errors
  had kept 716 Notepad frames withheld. Metrics scripts now report unlisted
  foreground and native-metadata codes (previously shown as `other`) and the
  `walk_lease` counters. Tests: walker 46, metrics scripts 19.
- **Window walker:** native ignore, include and protected-app checks judge both
  the raw executable and the logical app name through the shared contact gate.
  Tests: walker 46 passed. Frontend export and `release-local` DesktopBuild
  (`20261017T003502074Z-Desktop-Build-659f90c5`, 3m53s, 1,080 artifacts reused)
  passed; not deployed.

## Content screening stage 1 (2026-10-15)

In-memory OCR screening, redaction and UIA fail-open windows
([content screening](docs/CONTENT_SCREENING.md)), the `screenpipe-capture-policy`
crate and `redact_one` detector fixes. **Evidence is focused unit/integration
tests and a `release-local` desktop build only**; no live capture trial, no
measured OCR/screening overhead, non-Windows paths uncompiled. Final evidence:
redact lib 173 (`20261015T035530586Z-Root-Test-8795510b`), engine
event_driven_capture 85 (`20261015T035636948Z-Root-Test-6b55b695`), capture-policy
46 (`20261015T032803895Z-Root-Test-a54724ec`), screen 30
(`20261015T032834668Z-Root-Test-0ca3cf16`), config recording 13 single-threaded
(`20261015T032935042Z-Root-Test-9c356082`), capture 26
(`20261015T032956627Z-Root-Test-38e447cd`), RootFmt
(`20261015T035521989Z-Root-Fmt-f5a2f34a`), DesktopFmt
(`20261015T033635936Z-Desktop-Fmt-fb87f377`), bindings current
(`20261015T052221936Z-Desktop-Test-bc601965`), `release-local` DesktopBuild
(`20261015T053610789Z-Desktop-Build-f56fee7f`), vitest 80/80 and `tsc --noEmit`.
A final extra-effort source review's blocker
(private-key bodies persisted on redaction) and should-fix findings were addressed
before commit. Known issue: `screenpipe-config` global-state tests can fail
intermittently in parallel runs; run that suite single-threaded.

## Windows UIA admission/text split (2026-10-14)

The [candidate handoff](docs/UIA_ADMISSION_TEXT_SPLIT.md) separates mandatory
privacy evidence from optional recording text. Required rules remain fail closed;
only verified privacy with unavailable optional text can use image/OCR fallback.
The candidate retains fresh per-attempt acquisition and original-deadline
invalidation retries, with distinct bounded phase budgets. SW-R18 remains open:
synthetic validation and a desktop build cannot establish live recovery or the
owner's 70%-within-half-budget target. No deployment or fresh capture session is
authorized by this source work.

## Fresh bulk UIA candidate (2026-10-14)

**SW-R18 remains open pending live production comparison.** Fresh per-attempt
property caches replace provider traversal; no tree or permission is reused
across attempts. Original-deadline invalidation retries, required-property checks,
fail-closed handling and independent focus checks remain. Hierarchy structure,
extension child/grandchild fallback and accessibility recording require broader
acquisition, detailed in the [handoff](docs/FRESH_BULK_UIA_HANDOFF.md).

Accessibility tests passed 238 with 23 live tests ignored; engine capture tests
passed 54, plus one numeric-endpoint and one notice-storage/query check. Numeric
collector tests passed six and isolated rollback PlanOnly tests passed four.
The separate manual fixture compiled and passed inert self-tests, without GUI
launch. DesktopCheck reused 1,084 external artifacts with zero rebuilt.
Release-local build results and exact hashes are recorded in the handoff.

The fresh baseline covers only about 456 seconds since the current ScreenWise
startup: 355 frames, 193 failed placeholders, 195 UIA-timeout-cause rows. Old
admission latency is unavailable. Recovery is a metadata proxy, not proof of
readable or correctly admitted capture. No unattended sampling was continued.
Production latency, asynchronous live event completeness, fixture provider/rule
transitions, input completeness and audio recovery remain unvalidated. No new
deployment, capture startup, visible fixture or firewall change was performed.

## Consumer report after 14:46 deployment (2026-10-13)

**SW-R18 remains open for useful live Screen/OCR coverage.** The owner reports
renewed keyboard text, but 419/452 and 531/558 active-monitor frames still fail
UIA inspection. Failed-placeholder foreground attribution and compact rule
messages are implemented as uncommitted source changes. RootFmt, 53 final engine
capture tests, 13 diagnostic tests, one simulated foreground sampling test and
one notice storage/query test passed with zero external artifact rebuilds.
No new application binary, deployment, production data read, capture or live
UIA/input test is included. Input completeness, native content-protection pauses
and audio delivery remain unresolved. The
[full bounded report and persistent-worker proposal](docs/CONSUMER_REPORT_20261013.md)
distinguishes supplied observations, source findings and outstanding validation.

## UIA capture regression repair (2026-10-13)

**SW-R18 follow-up — Deterministic budget defects repaired; live coverage unresolved.**
The [investigation note](docs/UIA_CAPTURE_REGRESSION_20261013.md) records the
confirmed owner deployment and supplied API report. An authorized interval
projection found most recorded tree timeout stops near the former 50 ms reserve
cutoff, alongside genuine native provider timeouts; diagnostic deduplication/caps
and missing successful-completion counts prevent a capture-restoration inference.

Keyboard probe budgets, acquisition-stamped permission freshness, full-deadline
traversal checks and separate freshly verified sampled-target executable metadata
are covered by 227 accessibility tests (23 live ignored), one inspected-target
attribution test and 89 engine capture regressions, all passed. RootFmt passed.
Sequential single-job release-local builds passed: recorder 4m11s
(785 external reused/zero rebuilt), desktop 8m55s (1,080 external reused/zero
rebuilt). Inert CLI version/help checks and metadata-only runtime/frontend/native
inventory and graceful-quit marker checks passed. Candidate artifact hashes are
recorded in the note; deployment remains a separate owner-run step. No fresh capture,
interactive desktop/UIA/input inspection, deployment or firewall change is included.
Per-frame walker/cache construction and discarded backoff state remain a separate
performance limitation requiring COM/thread-affinity design.

## Accessibility retrieval versus privacy verification (2026-10-13)

The current candidate separates missing accessibility data from unresolved privacy
verification. Native window checks precede UIA initialization and are rechecked
when retrieval fails. Screen/OCR admission proceeds when no applicable check
needs the missing tree; nested window/document exclusions, document URL rules,
protected-content URL dependencies and unverified native metadata remain
fail-closed. Exact causes and bounded unresolved rule references survive in
frame JSON, status and stored notices; private diagnostics preserve detailed
provider stages/errors and native decision context. See
[the rule applicability and reporting contract](docs/CAPTURE_PRIVACY.md#accessibility-retrieval-versus-privacy-verification-2026-10-13).

RootFmt, 219 accessibility tests (23 live tests ignored), 12 shared diagnostic
tests, 88 engine capture tests, 14 notice persistence/API tests and 72 focused
frontend tests passed. TypeScript no-emit checking and the 16-page static frontend
export passed; the existing unpdf import.meta build warning remains.
Sequential single-job, reduced-priority release-local builds passed: recorder
7m14s (785 external reused/zero rebuilt), desktop 15m42s (1,080 external
reused/zero rebuilt). The inert recorder --version smoke passed. Both Rust
lockfiles are unchanged. Earlier records below are historical checkpoints,
including the owner-interrupted build.
No new capture, desktop UIA/input inspection, deployment or firewall change is
included. The brief startup disconnected-monitor report and live provider behavior
remain outside synthetic validation.

## UIA capture failures and diagnostic flood (2026-10-13)

**SW-R18 — Reporting repair implemented; real-application capture coverage unresolved.**
Read-only production metadata confirmed incomplete accessibility inspection on
multiple monitor workers shortly after the bounded-UIA deployment. The failed
result withheld pixels/text and deliberately had no verified executable identity.
The engine incorrectly mapped that cause to no-safe-window and post-check failure;
preliminary bitmap permission reopened the same interval on each retry. The
reported 270 combined-reason notices represented 135 screen/OCR pairs.

The [reporting repair](docs/CAPTURE_PRIVACY.md#uia-failure-reporting-and-retry-transitions-2026-10-13)
keeps seven specific stop causes through frame JSON and persisted notice/API
diagnostics, preserves filtered window/URL candidates and private provider-stage/HRESULT/error
details in the opt-in sensitive sink, and only publishes
final inspected window-policy decisions. Existing historical rows are preserved.
The old debug-only tree stop cause was absent from ordinary logs and was not
written to the sensitive sink, so the exact historical cause remains unknown.
That reporting-only candidate retained the original limits and unconditional
incomplete-inspection rejection. The current rule-dependent admission contract
is recorded above. A real-application regression from the recent traversal change
remains a priority; synthetic tests do not establish useful real-window capture
coverage.

214 accessibility tests passed (23 live tests ignored), 48 scoped capture tests and
14 notice-storage/API tests passed. All 58 focused status/notice UI tests, no-emit
TypeScript and the 16-page frontend export passed. Sequential single-job
release-local root and desktop builds passed, with zero external rebuilds.
Artifact hashes and exact build results are recorded in the implementation note. No new
capture, UIA provider inspection, deployment, restart, cleanup or firewall change
was performed by this repair.

## Large clipboard input lag (2026-10-12)

**SW-R17 — Hook-thread defect repaired and UIA work bounded; incident attribution and live validation outstanding.**
Clipboard reads and PII redaction previously ran in the same Windows message loop
that services global keyboard/mouse hooks. Expensive work now uses a separate
worker and a bounded nonblocking queue, with privacy rechecks, overload warnings,
content-free metadata fallback and preserved admitted-text shutdown flushing.

Read-only production diagnostics confirmed large multiline JSON paste records in
other applications, but did not identify the reported Firefox/Excel incidents or
measure clipboard processing duration. The separate UIA subtree/provider path is
now bounded in the 2026-10-13 follow-up, with provider cancellation and installed
behavior still unverified. See the
[investigation, evidence and limits](docs/LARGE_PASTE_INPUT_LAG.md).
The owner subsequently reported that Notepad pasting was OK while Firefox's
console and Claude in Excel lagged. This raises destination-specific UIA/provider
and browser/editor work as investigation priorities; the Excel WebView hosting
detail and a controlled comparison remain unverified.

199 accessibility unit tests passed, with 23 live tests ignored; eight new
regressions exercise synthetic stalled readers, large JSON, overload, privacy and
shutdown. RootFmt and inert recorder CLI smoke passed. The release-local recorder
build passed with 785 external artifacts reused and zero rebuilt. DesktopBuild
passed with all 1,080 external artifacts reused; artifact hashes and exact scope
are recorded in the investigation. No capture, live
paste reproduction, deployment, restart or firewall change was performed.

The UIA follow-up replaces bulk subtree caching with per-element requests and
checks node/depth/text/time budgets before further provider work. It sets short
native provider waits and a failure cooldown, discards incomplete inspection,
and withholds the frame before persistence/OCR fallback. This can reduce capture
for large, deep or slow windows; client waits do not guarantee provider cancellation.
213 accessibility tests (23 live ignored), 45 scoped engine tests, RootFmt, inert
CLI smoke and both sequential single-job release-local builds passed. Fourteen
new tests use fake providers and synthetic text. All external artifacts were
reused; hashes/evidence are recorded in the investigation. The live Firefox/Excel
comparison and incident attribution remain outstanding. That initial bounded-UIA
candidate was subsequently superseded by the owner-deployed accessibility/privacy
candidate.

## Outstanding stale monitor status (2026-10-12)

**SW-R16 — Repair implemented; hardware validation outstanding: Obsolete monitor scopes remain in current status.**
The dashboard displayed a generic monitor row saying "Computer is locked" with
a check age of approximately 248,000 seconds alongside current named displays
with different status. Read-only authenticated status and monitor metadata
confirmed that the affected monitor ID was absent from the current enumeration;
its retained lock-related check had aged to approximately 249,000 seconds.
Current monitor checks and global privacy admission were fresh and admitted.
Windows session lock applies to all monitors; these rows do not establish that
one display remained independently locked. Check age measures time since that
observer's last check, not the duration of a confirmed continuing lock.

The process-session diagnostic and evidence stores retain entries by numeric
monitor scope. Monitor task shutdown does not retire those scopes, and the
dashboard constructs its source list from all retained observations/evidence.
IDs missing from current monitor metadata fall back to generic "Monitor" labels,
allowing historical lock/redaction states to appear beside current displays and
affect aggregate status. The exact topology event that changed the IDs was not
established by this investigation.

The [disconnected-monitor repair](docs/DISCONNECTED_MONITORS.md) retires obsolete
scopes while preserving diagnostic history, stops removed capture/HD producers,
and distinguishes unavailable topology from confirmed monitor removal. Overview
summaries and alerts omit disconnected monitors; source drill-down shows
Disconnected and last-seen time. Connected monitors with stale producers remain
visible. Synthetic regressions cover ID replacement, disconnect/reconnect,
session restart, retained lock states, unavailable topology and aggregate status.
Hardware disconnect/reconnect and installed behavior remain outstanding; no new
capture session, recording restart, deployment, firewall change or captured-content
inspection is part of the repair. Commands and build evidence are recorded in
the linked implementation note.

Sources: [live evidence/check store](crates/screenpipe-config/src/live_capture_status.rs),
[diagnostic current-state store](crates/screenpipe-config/src/capture_diagnostics.rs),
[monitor task lifecycle](crates/screenpipe-engine/src/vision_manager/manager.rs),
[dashboard classification](apps/screenpipe-app-tauri/lib/recording-status-dashboard.ts),
[monitor label fallback](apps/screenpipe-app-tauri/lib/recording-monitor-names.ts).

## Graceful deployment shutdown (2026-10-09)

112 synthetic deployment checks and twelve focused native checks passed: ten new
quit checks (including hidden native IPC transport) and two existing degraded/early
shutdown-marker checks. Formatting, desktop integration checking, frontend export
and Pi direct API/SDK checks passed. The parked external-client MCP bridge was
excluded. [Artifact evidence and command details](docs/GRACEFUL_DEPLOYMENT_SHUTDOWN.md)
identify the selected release-local candidate and preserved unrelated edits.

Source milestone `1fe902f46`; the desktop release-local build reused all 1,080
external artifacts and rebuilt only the app. The unchanged recorder was reused.
The two actual quit-only release smoke cases returned exit 2 without session/data
initialization. The private hashed candidate is prepared and remains uninstalled.

Support detection on the installed legacy executable was read-only: it lacks both
the marker and protocol metadata. A manual tray Quit is needed once for bootstrap.
No quit command was sent to it. Installed shutdown during recording, real cleanup
failure handling and automatic capture restart remain untested. No deployment,
firewall mutation, captured-content inspection or interactive capture validation
was performed. These changes do not close the existing privacy/firewall findings.

## Recording-status implementation (2026-10-09)

All 13 agreed tasks have an explicit outcome in the
[implementation record](docs/RECORDING_STATUS_IMPLEMENTATION.md). Its validation
and candidate section is the authoritative current delivery state. Implementation
commit: feabd1572; deployment-startup and listener milestones: a17770805, fc82384bf.

217 focused checks passed: 66 native, 76 frontend, two listener and 73 deployment
checks. Final bindings, TypeScript, the 16-page static export, formatting and desktop
integration checking passed. Both release-local builds passed; the hashed candidate
was prepared without deploying or launching the GUI. Twenty-three live UIA tests remain ignored. These
results cover synthetic behavior, not new interactive capture or installed behavior.

SW-R04, SW-R06, SW-R08, SW-R12 and SW-R15 now have implemented repairs and scoped
regressions. The CLI server also retains the durable-deletion retry worker through
its serving lifetime, matching desktop startup. Other source-review findings below
remain open. Full privacy/firewall validation is not claimed. No deployment,
firewall mutation or newly started capture is part of this batch.

## System-wide source review and owner priorities (2026-10-09)

**Owner priorities: SW-R04, SW-R06, SW-R08, SW-R12 and SW-R15** (original review
findings **4, 6, 8, 12 and the timezone rewrite**). These are the owner's selected
priorities because of the features they use and the practical impact on them;
no relative ordering within this group was specified. They take precedence for
follow-up planning over the review's generic P1/P2 ranking. The other findings
remain recorded and open, rather than being accepted as harmless or closed.

| Priority ID | Practical issue | First verification / repair direction |
|---|---|---|
| SW-R04 | Failed media eviction forgets the file path, leaving recordings on disk without a retry job. | Simulate a locked/inaccessible file; retain durable deletion jobs and verify successful retry after the failure clears. |
| SW-R06 | Retention is not restored after a full backend restart. | Enable retention in a synthetic store, restart the backend, and check active policy; restore saved policy after every successful startup and retry initial startup failures. |
| SW-R08 | Windows audio format fallback leaves downstream sample-rate metadata unchanged. | Simulate preferred-format rejection and a different accepted rate; propagate the actual opened configuration through a startup handshake. |
| SW-R12 | CORS accepts lookalike localhost domains; unauthenticated health exposes detailed metadata. | Test exact origin parsing and the unauthenticated response contract; separate minimal readiness from authenticated detailed health. Browser loopback restrictions remain a separate boundary. |
| SW-R15 | Timezone conversion changes timestamp-shaped captured text. | Pass synthetic OCR/transcript/text values through response conversion; preserve content verbatim and convert only explicitly identified timestamp metadata. |

### Scope and evidence

The review covered the main capture, input, audio/transcription, storage/retention,
API/authentication, timeline, scheduling, settings, lifecycle, chat/AI and deployment
paths. It began on `screenwise` at `33e794ebe`, including then-pending audio recovery
and deployment edits. This record was added at `0f8829b61`; it is a record of that
review, not a new exhaustive audit of intervening changes or every inherited module.

**Historical review state:** all entries below were open at that review. The later recording-status batch implements SW-R04, SW-R06, SW-R08, SW-R12 and SW-R15 with scoped synthetic regressions; see its [implementation and validation record](docs/RECORDING_STATUS_IMPLEMENTATION.md). Their real hardware/runtime validation remains separate. Other findings remain open; incidental cache invalidation does not close all of SW-R05. Caller/data-flow tracing
supports the described triggers; hardware reproduction and finding-specific
regressions remain outstanding. Existing frontend checks passed: **98 tests in
11 files**, using the installed Vitest runner with one worker. Those checks cover
source citations, Pi event routing, chat storage/queue controls, recording status,
network policy, settings snapshots, recording controls, deletion-result handling,
API URL boundaries and timeline cache isolation. Passing these existing tests does
not validate or close the newly identified gaps. No native build, capture session,
private recording inspection, deployment or firewall change was part of the review.
This documentation update makes no runtime repair or additional test claim.

### Findings and suggested follow-up

IDs SW-R01 through SW-R12 preserve the original numbered review. SW-R13 through
SW-R15 identify its three additional findings. P1/P2 are the original generic
review priorities, separate from the owner's practical priorities above.

1. **SW-R01 — P1: URL exclusions omit UI input capture.** `ignored_urls` reaches
   vision configuration but not input admission; typing or pasting into an excluded
   browser page can still persist text in `ui_events`. Extend URL policy to input
   capture and test ordinary text/clipboard input on an excluded synthetic page.
   Sources: [recording configuration](crates/screenpipe-engine/src/recording_config.rs),
   [Windows input hooks](crates/screenpipe-a11y/src/platform/windows.rs).
2. **SW-R02 — P1: Schedule modality choices are not enforced.** The monitor sets
   one global pause flag; `current_record_mode()` has no callers. An active
   audio-only or screen-only rule therefore permits both otherwise-enabled
   modalities. Apply and test separate modality gates, including rule transitions.
   Source: [schedule monitor](crates/screenpipe-engine/src/schedule_monitor.rs).
3. **SW-R03 — P1: Monitor selection can broaden to all displays.** Deselecting
   the last tile produces an empty list that the engine treats as all monitors.
   A separate deliberate compatibility fallback also starts all monitors when no
   selected monitor starts. Preserve the user's scope and report unavailable
   selections; test empty selection, disconnects and capture-start failure.
   Sources: [recording settings](apps/screenpipe-app-tauri/components/settings/recording-settings.tsx),
   [vision manager](crates/screenpipe-engine/src/vision_manager/manager.rs).
4. **SW-R04 — P1; OWNER PRIORITY: Failed media eviction loses the file's retry path.** Database
   paths are cleared before unlinking. A locked/inaccessible file can remain on
   disk without a reference or retry job, in manual eviction and media-only
   retention. Reuse durable deletion jobs and test unlink failure and later retry.
   Sources: [database eviction](crates/screenpipe-db/src/db.rs),
   [data routes](crates/screenpipe-engine/src/routes/data.rs),
   [retention](crates/screenpipe-engine/src/retention.rs).
5. **SW-R05 — P2: Screenshot copies outlive eviction/deletion.** Eviction misses
   the extracted-frame cache, which can serve a previously extracted file before
   checking the database for up to 30 minutes; background retention also misses
   cache invalidation. Separately, frame responses permit public caching for seven
   days. Invalidate derived files/caches and review private/no-store response policy;
   test previously viewed frames after eviction and deletion.
   Sources: [frame routes](crates/screenpipe-engine/src/routes/frames.rs),
   [data routes](crates/screenpipe-engine/src/routes/data.rs),
   [retention](crates/screenpipe-engine/src/retention.rs).
6. **SW-R06 — P2; OWNER PRIORITY: Retention is lost on backend restart.** Desktop
   startup applies saved retention once after a 20-second delay. A later full
   backend restart creates disabled retention state without reapplying it, while
   the UI's selected mode still comes from saved preferences. Restore policy on
   each backend startup and make initial readiness failures retryable.
   Sources: [desktop startup](apps/screenpipe-app-tauri/src-tauri/src/main.rs),
   [retention startup](apps/screenpipe-app-tauri/src-tauri/src/retention.rs),
   [server state](crates/screenpipe-engine/src/server.rs).
7. **SW-R07 — P2: Cancellation during recovery merge can duplicate audio.** The
   reconciliation task can be aborted while its blocking merge continues. The
   primary recording is replaced before its recovery journal is written, leaving
   merged primary and original secondary chunks eligible for another concatenation.
   Establish durable merge state before replacement and test cancellation at that
   boundary, including restart recovery.
   Sources: [reconciliation](crates/screenpipe-audio/src/audio_manager/reconciliation.rs),
   [audio manager shutdown](crates/screenpipe-audio/src/audio_manager/manager.rs).
8. **SW-R08 — P2; OWNER PRIORITY: Windows fallback reports the preferred format.**
   WASAPI fallback can open a different sample rate while returned metadata still
   describes the rejected preferred configuration. Durations, playback speed and
   transcription input can then be wrong. Return the configuration actually opened
   and verify downstream sample counts/resampling with different synthetic rates.
   Source: [audio stream startup](crates/screenpipe-audio/src/core/stream.rs).
9. **SW-R09 — P2: Delayed audio startup can outlive capture stop.** An unowned
   task sleeps one second before starting audio; session stop does not cancel/join
   it. A quick stop can leave devices/workers starting afterward. The manual pause
   gate still denies samples, so this finding does not establish captured-content
   leakage. Own startup and cancel/join it before stopping the manager.
   Source: [capture session](apps/screenpipe-app-tauri/src-tauri/src/capture_session.rs).
10. **SW-R10 — P2: Chat deletion suppresses filesystem failures.**
    `deleteConversationFile()` catches errors, while callers depend on rejection
    to report failed deletion. A locked/inaccessible chat can remain while the UI
    treats it as deleted. Propagate failure and test retry/reporting behavior.
    Sources: [chat storage](apps/screenpipe-app-tauri/lib/chat-storage.ts),
    [history view](apps/screenpipe-app-tauri/components/chat/chat-history-view.tsx).
11. **SW-R11 — P2: An in-flight save can recreate a deleted chat.** Streaming
    autosave and deletion lack a shared write barrier/tombstone. A save underway
    can finish after removal. Serialize deletion with saves, invalidate outstanding
    writers and test deletion during a response with delayed filesystem operations.
    Source: [conversation persistence](apps/screenpipe-app-tauri/components/hooks/use-chat-conversations.ts).
12. **SW-R12 — P2; OWNER PRIORITY: CORS matches localhost prefixes.** Origins such
    as `https://localhost.attacker.example` pass the prefix check. Unauthenticated
    `/health` includes hostname, device details and meeting status. Cross-origin
    exploitation depends on browser loopback protections; the application's origin
    predicate itself is incorrect. Match exact parsed origins and reduce the
    unauthenticated response, preserving authenticated detailed status consumers.
    Sources: [server CORS/auth](crates/screenpipe-engine/src/server.rs),
    [health response](crates/screenpipe-engine/src/routes/health.rs).
13. **SW-R13 — Additional; macOS: Audio fallback drops app exclusions.** Process
    Tap startup failure falls back to SCK capture without the tap's per-app audio
    exclusions. Fail closed when exclusions cannot be enforced, or provide an
    equivalent fallback. Windows relevance is limited; platform testing is pending.
    Source: [audio stream startup](crates/screenpipe-audio/src/core/stream.rs).
14. **SW-R14 — Additional: Always On has a daily gap.** The preset ends at
    `23:59`, but schedule end times are exclusive. The final minute of each day is
    excluded, with observed pause timing subject to polling. Represent a complete
    day explicitly and test both sides of midnight.
    Sources: [schedule settings](apps/screenpipe-app-tauri/components/settings/schedule-settings.tsx),
    [schedule monitor](crates/screenpipe-engine/src/schedule_monitor.rs).
15. **SW-R15 — Additional; OWNER PRIORITY: Timezone rewriting changes content.**
    Recursive JSON conversion interprets every timestamp-shaped string, regardless
    of field, so an exact timestamp appearing as captured text can be rewritten in
    API output. Preserve text payloads verbatim and convert only timestamp metadata;
    test RFC3339 and bare SQLite-shaped strings in both content and metadata fields.
    Source: [timezone middleware](crates/screenpipe-engine/src/routes/timezone.rs).

Microphone acquisition already uses a permit separate from foreground visual
protection. Historical transcription reconciliation remains conservatively
output-gated; this is the existing documented limitation in
[capture diagnostics](docs/CAPTURE_DIAGNOSTICS.md), not another new review finding.

## Realtime recovery and local deployment (2026-10-09)

Integrated realtime/batch recovery worker ownership, corrected batch descriptions,
new-store realtime defaults and profile-aware local deployment/startup scripts.
Existing saved transcription settings are preserved. The installation directory
keeps its legacy name; manifest profile and source artifact paths identify the
actual build. Profile selection does not weaken authentication, runtime checks,
firewall validation, data separation, process guards or rollback.

63 deployment checks, three focused audio recovery tests, formatting and the final
frontend export/type check passed. Commands, cache adoption and warnings are in
[build notes](BUILD_NOTES.md#realtime-recovery-and-local-deployment-2026-10-09).
Prior status milestone checks remain applicable to unchanged status/control code.
No dependency, toolchain, profile definition or lockfile changes were made.

Recorder `release-local` build passed in 3m54s (785 external reused/zero rebuilt;
nine workspace reused/ten rebuilt), followed by inert CLI checks. Recorder SHA256:
`68B1A83FEB800EA910E001B8AA15355A6EC3409DC42414089F28BE31104A4FED`.

Desktop `release-local` build passed in 9m05s (1,065 external reused, 15 new
variants, zero unexpected rebuilds; nine workspace reused/nine rebuilt).
Desktop SHA256:
`40568A99DBD9AFE5DBF18BFDD9874C7E0E588AFE5C76069958292A20F2E245EB`.
The selected OpenBLAS/ONNX Runtime DLLs match provisioned inputs; other required
sidecars/assets are present. Candidate inventory reuses these build outputs,
without copying models or replacing the installed runtime. Deployment/startup
preflight against the installed runtime remains an owner-run step.

Preparation does not validate installed GUI appearance, live audio/transcription
latency, resource use during a call or OS notification delivery. No installed
runtime was replaced, startup registered, capture started, live settings edited,
private recording inspected or firewall changed. The desktop is not launched by
these checks. Existing stores using batch mode need an explicit settings change
at an agreed interruption point to use normal realtime processing.

## Named sources and floating status validation (2026-10-09)

Implemented the separate always-on-top corner dashboard with six primary data
types, expandable derived types, current-session audio names, detailed Status
access and explicit recording controls. Listening/Watching are distinct from
Recording/Capturing, policy pauses, errors and unconfirmed evidence. Status request
failures show fixed timeout/HTTP/invalid-response reasons without inferring that
the backend process has exited. Policy state is not treated as a periodic callback;
stale operational blockers remain explicit.

119 unique frontend checks, 15 unique engine checks and two native binding checks
passed, together with TypeScript, final Next export, formatting and desktop check.
See [build notes](BUILD_NOTES.md#named-sources-and-floating-status-validation-2026-10-09)
for commands, the repaired assertion/formatting failures and cache counts.
No dependency, profile or lockfile changes were made.

The recorder production release passed in 8m31s (785 external artifacts reused,
zero rebuilt; 11 workspace artifacts reused, eight rebuilt). Inert CLI checks
passed. Recorder SHA256:
`FAA9977DB78FCDD95B9CBFAA06CBF1AD06D6E28407CF96C1A80AE52DF42D59EC`.

The desktop production release passed in 14m18s (1,080 external artifacts reused,
zero rebuilt; ten workspace artifacts reused, eight rebuilt). Desktop SHA256:
`FC79BDA7F0FB3C04CC89C8B7FCF711DCC9C3A70A47E1972EF65E8BC55A4E9F27`.
Both builds reported zero new external variants and zero unexpected rebuilds.

Applying saved screen/keyboard/clipboard/pointer preferences can briefly restart
other active producers. The new native command does not resume an absent/manual
pause or clear existing device/privacy pauses. Audio controls resolve exact
current authenticated device identity. Controls are requests, not evidence of
active recording; unavailable settings, rejected operations and uncertain state
remain visible. Pointer off stops event storage while hooks can still trigger
permitted visual capture. Derived types remain linked to their source; independent
derived-data and activity-metadata controls are not implemented.

Device names need no blanket local UI redaction. They are separate bounded
authenticated metadata, not persisted generic notice text. Historical names need
reliable session/source identity before a name can be attached to an older ID;
that mapping remains unimplemented. Keep/Discard and pending review remain separate.

No installed GUI/device-control/notification trial or continuous-capture claim is
made. No new capture, private-content inspection, deployment or firewall change
occurred. The built desktop executable is not launched by these checks.

## Compact recording status release validation (2026-10-09)

Implemented grouped Visual, Audio and Input/activity icons with distinct
recording, quiet, policy-pause, error and unknown states; expandable source details;
background combined warnings; and a date/group/data-type/condition/scope-filtered
status-log list with bounded cursor pagination. Reasons and rule references use
closed diagnostic fields; arbitrary stored text is not rendered. Pending-review
and Keep/Discard implementation remain separate.

89 focused frontend checks, 13 engine notice tests and one native notification
ownership regression passed. TypeScript, final Next production export, formatting
and desktop check passed. The native test warmed 15 missing external codegen
variants in the established cache, with zero unexpected rebuilds. See
[build notes](BUILD_NOTES.md#compact-recording-status-release-validation-2026-10-09)
for commands and cache counts. No lockfile or dependency changes were made.

The recorder production release passed in 6m05s and passed inert CLI checks.
Recorder SHA256:
`1DF7B90A7EA5BE6BF1D775FC00E8BF09F4781A0FD29A2BE1623B9D86DE00E98D`.

The desktop production release passed in 10m23s, reusing all 1,080 external
artifacts and rebuilding only two workspace artifacts. Desktop SHA256:
`0B72B5C8D086B46943A176DEDBAE4F0DBD1E0BB6A7B800DBC38375AF836390C3`.

The primary reminder cadence is a 60-second sustained unexpected problem and
15-minute continuing-incident debounce. Expected policy pauses and ordinary
silence/sparse input do not generate repeated fault warnings. Native delivery
requires the existing preference and granted permission. The home webview must
remain alive; its 30-second heartbeat expiry restores legacy notification fallback
without changing capture gates or recovery. Legacy fallback retains its older
cadence. No independent system service, guaranteed suspension-time delivery,
complete activity-metadata instrumentation or continuous-history proof is claimed.

Compilation and controlled fixtures do not verify installed GUI appearance,
real microphone behavior or OS notification delivery. No live capture, captured
content inspection, deployment, desktop launch or firewall change occurred.

## Production release build milestone, 2026-10-08

Capture-policy implementation `3ea64c8c7` passed canonical `RootBuild` and
`DesktopBuild`, each with `-BuildProfile release`, after plan inspection. Root
completed in 8m24s (785 external reused/zero rebuilt, 11 workspace reused/eight
rebuilt); desktop completed in 13m34s (1,080 external reused/zero rebuilt, ten
workspace reused/eight rebuilt). Both observations were complete, with no new
external variants or unexpected rebuilds. Existing caches/native setup were reused
without cold-cache override, acquisition or cleanup.

The 54 synthetic deployment-script checks passed. The rebuilt release recorder
passed inert version/help/record-help checks; the desktop executable was not
launched. Existing frontend export/type and focused-test results remain applicable.
Both lockfiles were unchanged. Release artifact SHA256 identities:

| Artifact | SHA256 |
|---|---|
| `target/release/screenpipe.exe` | `C6D77DCDA3D095EDD6B2F0FE87ACBA53C06FE2E17255BF76E5990126B890E397` |
| `apps/screenpipe-app-tauri/src-tauri/target/release/screenpipe-app.exe` | `0687C07EAD7B791DD0435BB8839697B7F58C1DF209BD1694EB58767659B12ECB` |

No live capture, interactive validation, production-data read, firewall change,
deployment or restart occurred. The active installation still runs its previous
artifacts. Installed-package preflight, hardware microphone signal and live
transition behaviour remain separate validation steps; compilation does not
resolve the previously observed silent microphone input.

## Launcher concurrency, 2026-10-08

Opt-in root/desktop overlap retains same-cache, desktop shared-staging and default
serial exclusion. Synthetic isolated-worktree validation passed 12 OS-lock,
97 launcher, 18 cache and 84 trial-profile assertions. The two-launcher test held
root stub Cargo while desktop stub Cargo completed, with independent evidence.
Same-cache/evidence-override, desktop staging and junction refusals plus failure
release passed. See [exact commands and limits](BUILD_NOTES.md#launcher-concurrency-protocol-2026-10-08).
Integration repeated all 211 assertions successfully. Real concurrent release
operations used the existing caches with two jobs each: root passed in 33.83s
with 785 external and 19 workspace artifacts reused, none rebuilt. Desktop
passed in 11m52s after a generated Tauri asset timestamp forced one workspace
relink (1,080 external reused/zero rebuilt, 17 workspace reused/one rebuilt).
Speedup measurements and Windows PowerShell 5.1 execution remain unvalidated.

## Microphone admission and pause ordering, 2026-10-08

Microphone acquisition, queued/background/live transcription, SQLite writes and
delayed callbacks now carry modality/device permits independently of visual
exclusions and Windows foreground/protection uncertainty. Output protection is
retained. Default lock, schedule, audio/device disable and explicit manual
all-recording pause still revoke affected work; resume cannot revive old permits.
The authenticated session-only `GET/POST /recording/privacy` exposes the manual
pause flag. Desktop stop sets it before awaiting shutdown, and startup completion
respects newer requests. Version-1 historical protection notices retain their
original microphone meaning; current notices describe screen/output suppression.

Eight policy tests, 15 audio privacy tests, 15 synthetic recorder tests, 18 engine
privacy tests, 21 protection tests and 43 event-driven tests passed. These are
overlapping selections, not an aggregate count. They cover microphone continuity
during visual protection, common-gate rejection, device-generation revocation,
buffered tails, queued database/callback rejection, partial shutdown, queue
pressure/loss, automatic device switch-back and deterministic newer-pause races.
An initial combined engine run exposed three test-status isolation failures;
isolating test writer status repaired them without clearing production degradation.

Six interval-store tests also passed, including warning before rejection without
polling, pressure deduplication, recovery, exact numeric loss and late-registration
replay. A fixed numeric callback now logs diagnostic storage pressure and rejected
deliveries directly, independently of SQLite and Timeline queries.

Independent read-only review used **gpt-6-astra / high**. Its six findings were
fixed: sticky automatic-recovery disablement, desktop start overwriting a newer
pause, unscoped optional macOS tap chunks, device resume overwriting a newer
pause, superseded preference diagnostics and missing direct pressure/loss logs.
The reviewer confirmed resolution
by source inspection; it did not execute tests or inspect captured contents.

Final desktop checking and 11 focused `recording_` tests passed, including the
blocked-start/newer-pause case. They reused all 1,084/921 external artifacts with
none rebuilt. Canonical formatting and whitespace checks passed; both lockfiles
are unchanged.

The final engine `release-local` build passed with all 785 external artifacts
reused and none rebuilt (nine workspace artifacts reused, eight rebuilt).
Inert CLI version/help checks passed. This is not a production-release result.

The final desktop `release-local` build also passed (5m49s), reusing all 1,080
external artifacts with none rebuilt; ten workspace artifacts reused and eight
rebuilt. The desktop application was not launched.

Frontend type checking/export passed with the existing `unpdf` warning. No capture
session, captured-content read, model/dependency acquisition, firewall change or
deployment was performed. Hardware callback/race behavior and macOS/Linux builds
remain unvalidated. Paused OS streams may remain allocated, and the shared model
can reset when switching devices. See [policy/coverage limits](docs/CAPTURE_DIAGNOSTICS.md).

## Capture interval diagnostics, 2026-10-08

Subsequent unaffected-monitor implementation: a consistent verified foreground
on another monitor bypasses its global UIA tree and trigger labels, allowing
admitted local bitmap/OCR work. Pixel admission remains based on every local
overlapping window: excluded foreground, background and spanning windows retain
redaction/isolation behavior. Missing enumeration, unknown native association,
changed HWND/PID within evaluation and monitor changes across policy phases
remain fail closed. Protected-content/lock/schedule policy and audio retention
were not changed; no proposed monitor grouping UI was built.
Passed 69 synthetic screen-policy and 43 event-driven engine tests, with all
433/685 external artifacts reused and zero dependency rebuilds; canonical
formatting passed. The updated engine `release-local` build passed (785 external
artifacts reused, zero rebuilt; 13 workspace artifacts reused, four rebuilt),
followed by inert version/help checks. These tests do not establish live WGC/UIA race behavior,
occlusion correctness or complete privacy coverage. Existing inactive-monitor
preferences still determine whether a worker captures. See
[per-monitor behavior and limits](docs/CAPTURE_PRIVACY.md).

Content-free interval observations now persist independently of capture admission
for screen acquisition/storage/OCR, accessibility, input, microphone/output and
transcription producers. Fixed reasons distinguish protection matches, uncertain
checks, exclusion rules, partial redaction, fallback, silent samples, missing
callbacks and processing deferral. Each source/channel/numeric scope retains
onset and links changed segments; unchanged state is deduplicated. Authenticated
Timeline responses retain currently open explanations across date boundaries and
expose diagnostic capacity/loss status. Existing admission policies are unchanged.

Passed synthetic checks: four config interval-store tests, ten notice persistence
tests, 20 content-protection tests, 41 event-driven capture tests, one engine rule
provenance test, 66 screen-policy tests, 11 keyboard privacy tests and 16 Timeline
tests. The live keyboard test remained ignored. Canonical formatting and whitespace
checks passed. The engine `release-local` build passed with all 785 external
artifacts reused and zero dependency rebuilds (nine workspace artifacts reused,
eight rebuilt). Inert `--version`, `--help` and `record --help` checks passed.
No captured contents were read and no capture session, firewall
change or deployment was performed. See [coverage and remaining
limits](docs/CAPTURE_DIAGNOSTICS.md), including crash tails, provider paths and
configuration-index stability; this is not complete producer or runtime validation.

## Audio segment search and Pi evidence guards, 2026-10-08

Audio search now returns individual background transcription rows rather than
collapsing rows sharing a chunk/offset. Exact FTS matches select the matching row,
and tied segment ordering is stable across merged live/background pages. The API
adds an optional background `transcription_id`; live references retain negative
chunk IDs. Counts use the same speaker/hallucination admission filters. Exporter
references preserve distinct segments instead of deduplicating them by chunk.

Pi exposes bounded audio/text/input `q` searches. An empty exact audio search
scans at most ten pages/1,000 rows under the same time range and request deadline
for possible spelling/spacing variants and nearby text. Approximation and
unfiltered candidates are explicitly labelled. The tool computes displayed
segment timestamps and returns one text copy per reference. Completed-message
guards preserve stored quotations and replace unsupported error/empty claims
with uncertainty. Recording-mode draft streaming waits for this guard. Explicit
supported English date/time ranges constrain requests; other date wording,
summary accuracy and relevance still depend on model behavior. Approximate
matches, retained offsets and speech recognition do not establish exact words
spoken, word timing, call apps, participants, speakerphone status or completeness.

Passed synthetic checks: four SQLite regressions, ten search/API unit tests, one
authenticated router integration, 25 JavaScript retrieval/guard tests, pinned SDK
registration/tool/message hooks and 74 exporter checks. Local inference passed
matching-context, empty-success and request-failure fixtures using the existing
model/runtime. The final four-case run also checked automatic titles with zero
recording requests. Five inert Python runtime/output-isolation checks passed.
Prompt-only trials exposed inconsistent quotes and error claims;
the final guards address those tested paths. No packages/models were downloaded,
recording started or firewall rules changed. Both Rust lockfiles are unchanged.
Build commands, cache observations and artifact milestones are recorded in
[BUILD_NOTES.md](BUILD_NOTES.md).
Quick recorder/desktop builds passed in 3m58s/6m49s. Full recorder/desktop releases
passed in 12m16s/19m35s, reusing all 785/1,080 external artifacts and rebuilding
seven workspace artifacts each. Ten final desktop recording/runtime/event-routing
tests passed. The final extension-only title/list-argument amendments passed
their direct SDK/JavaScript/local-model checks and are embedded in the full GUI
release. Matching Pi assets are in the ignored release output; the running
deployment remains unchanged. Release recorder version/help checks passed without
capture. These builds do not establish live GUI/capture or privacy/firewall behavior.

## Global foreground blockers and active-monitor queries, 2026-10-06

Excluded foreground windows are now evaluated for diagnostic purposes even when
they are on another monitor. Local monitor acquisition rules are unchanged:
another monitor's excluded foreground does not grant a local fallback or by
itself prohibit an otherwise permitted full-monitor frame. Structured blocker
records retain executable basenames and fixed reasons; unavailable identities
stay unknown. Foreground windows absent from enumeration receive a distinct
uncertainty code, not an inferred configured exclusion.

New frame metadata records nullable `foreground_monitor` and `is_active_monitor`,
plus `foreground_monitor_changed`. Before/after enumeration samples and the
capture/pre-UIA/post-UIA monitor samples must agree; differing knownness or monitor
ownership clears the association. Changed foreground identity during enumeration
withholds pixels rather than accepting an inconsistent snapshot. Sampling does
not prove continuous focus between observations. Native monitor ownership is
not the primary display, pointer location or billable activity.

Authenticated OCR search now accepts `active_monitor=true|false`. SQLite applies
the stable typed-boolean filter before pagination and to the result count.
Unknown/legacy/malformed/changing metadata matches neither value; omit the filter
for historical or uncertain coverage. Other content types return a validation
error. Cache identity includes this filter. Redacted active-monitor frames remain
searchable even though their older `focused` flag is false. DigiTrack's guide
documents redaction codes, global versus local blocker roles, the query and its
coverage limits. No new schema migration, authentication change or data backfill
is required.

Background checks passed: 65 capture-policy tests, four SQLite integration tests,
nine search/API unit tests, 41 engine capture tests and one synthetic paired
capture/persistence smoke (120 total). They include another-monitor excluded
foreground diagnostics, sticky unknown monitor transitions, redacted-frame
metadata, legacy null preservation, malformed JSON and filtering/counting/paging
with both empty and FTS queries. Root/desktop formatting passed and neither Rust
lockfile changed. These checks do not validate the new metadata against live
Windows focus; that remains a scoped post-deployment observation. No new GUI,
recording session, synthetic input, model download or firewall mutation was
started for these checks. The owner's running deployment is left in place.

Quick recorder and GUI builds passed in 2m22s and 4m56s. Full release builds
passed in 6m15s and 10m52s, respectively. Every build reused all selected external
dependencies (785 root, 1080 desktop), with seven affected workspace artifacts
rebuilt and zero unexpected external rebuilds. Recorder quick/release version
and help smoke passed without starting capture. The expected macOS-only Swift
skip warning remains. All 585 tracked build inputs checked by file size/UTC
timestamp stayed unchanged; no artifact hashes were calculated. The new binaries
require deployment before any claim about their live foreground diagnostics.

## Capture blockers and safe Explorer fallback, 2026-10-06

The owner accepted the preceding monitor-association correction as verified and
authorized this subsequent enhancement, background tests, full release builds
and publication. New Windows event-driven frames store structured
`capture_privacy` JSON atomically with their frame. Authenticated OCR search and
frame-context responses expose it; old rows remain null with no backfill.
Blockers contain verified executable basenames and fixed reason codes only,
with a 32-entry cap and explicit truncation. No titles, URLs, document paths or
configured filter strings enter this field. Unavailable identities and later
UIA refusals remain unknown rather than being inferred from stale focus.
See [the field and policy reference](docs/CAPTURE_PRIVACY.md).

Ordinary Explorer folder classes may now serve as the already existing allowed
foreground-window-only fallback when excluded background windows overlap the
same monitor. Desktop/taskbar/unknown Explorer surfaces cannot, and explicit
Explorer exclusions still win. Background pixels remain blacked out; other
monitors do not borrow the foreground window. An exclusion discovered immediately
before UIA now invalidates an earlier full-monitor bitmap, preserving the
blocker evidence on a source-free inconsistent-focus placeholder.

Background checks so far: 62 screen/capture policy tests, three real SQLite
migration/persistence/search integration tests, 41 engine capture tests and one
API serializer test passed. The synthetic paired-capture smoke also persisted
the exact disclosure while bypassing accessibility/OCR extraction. The first screen-suite attempt had two incorrect
test expectations (scoped includes leave unrelated apps unrestricted, and
deterministic ordering places unknown blockers first); correcting the assertions
made the rerun pass without changing the established filter semantics. No new
capture session, focus change, synthetic input, model download or firewall
mutation was performed. Private synthetic database/image test artifacts are
not publication content.

The reviewed standalone screen test cache reused all 433 external artifacts.
The new SQLite integration target adopted its existing cache and created two
SQLx variants for its narrower dependency graph; no unexpected external rebuild
was reported. Engine tests reused all 685 external artifacts. Both Rust lockfiles
remain unchanged. A final process-identity guard rejects truncated/invalid UTF-16
path buffers instead of inventing an app identity; its additional regression and
the affected screen-suite rerun passed. Final quick builds passed for recorder
(1m25s, 785 external reused) and GUI (5m00s, 1080 external reused), rebuilding
only affected workspace artifacts. Non-recording recorder version/help smoke
passed. The full recorder release build passed in 6m23s with all 785 external
artifacts reused, seven workspace artifacts rebuilt and a passing non-recording
version/help smoke. The expected macOS-only Swift-skip build warning remains.
The full GUI release build passed in 11m39s, reusing all 1080 external artifacts
and rebuilding seven workspace artifacts. Source sizes/UTC timestamps for 592
recorded build inputs stayed unchanged across release compilation. No artifact
hashes were computed. These are compile and inert CLI checks, not new production
capture or performance measurements. Full and quick builds had zero unexpected
external rebuilds. Canonical root/desktop formatting and staged diff checks passed.

Outstanding: real Explorer-over-excluded-Excel operation and the GUI display of
these new app-level details have not been tested. Current GUI banners retain
their fixed explanation; the structured details are available in the database
and APIs. Per-frame metadata is not exhaustive interval coverage, and a
preexisting allowed-window-to-allowed-window focus race can pair an earlier
bitmap with later UIA text. Broader provider/occlusion/transition coverage,
reconciliation-worker shutdown catch-up and the original privacy/firewall
milestone remain open. The running deployment is not updated by a build/push.

## Windows per-monitor accessibility association, 2026-10-06

A reviewed owner-authorized short real-data export exposed the same foreground
accessibility tree stored against several monitor devices. Source review found
that the Windows tree walker ignored the capture worker's monitor scope. The
screenshot acquisition policy already evaluates each monitor separately; this
finding concerns text, element and metadata provenance and does not establish
that screenshot pixels were copied from another monitor.

The correction admits the foreground accessibility tree only on its owning
monitor, checks ownership again after acquisition, and uses OCR of already
privacy-checked pixels on other monitors. Those background frames no longer
inherit the foreground app/title or focused flag. Unverifiable ownership emits
the existing safe inconsistent-focus placeholder with a content-free local log
reason. A current-tree hash check also prevents OCR or changed-tree frames from
reusing stale accessibility-element references. Screenshot privacy admission,
authentication and historical recorded data are unchanged. A spanning window
has one accessibility owner; visible portions on other monitors use OCR.

Fifteen Windows tree-walker tests and forty event-driven capture tests passed,
including six new ownership, invalid geometry, negative-origin, metadata and
element-reference regressions. Canonical root formatting and `git diff --check`
passed. The first standalone accessibility test target required reviewed initial
cache adoption: four external variants rebuilt, with no unexpected external
rebuild. Its existing unused `press_key` test-helper warning remains. Engine tests
reused all 685 external artifacts. The scoped locked/offline `release-local`
recorder build passed in 3m07s, reusing 785 external artifacts and rebuilding five
workspace artifacts. Both Rust lockfiles remained unchanged.

Non-recording CLI help and three-monitor enumeration passed. Read-only effective
ActiveStore inspection found enforced existing exact-path outbound block rules
for this recorder and its FFmpeg/FFprobe sidecars, preserving loopback ranges.
This inspection is not a new outbound-connectivity test. A short real-data run
with independent foreground-monitor samples was prepared behind a fresh owner
readiness gate. The deployed full-release recorder has not been updated; no
production-artifact behavior claim or firewall mutation is made.

The first owner-approved sixty-second attempt ran under the isolated automation
account rather than the interactive desktop. All 598 foreground samples were
unavailable, UIA initialization failed, privacy gates paused acquisition and no
frames were written. It is an invalid monitor-association test, not a pass.
Health returned 200; protected requests returned 403 without a token, 403 with a
wrong token and 200 with the matching local token. OS endpoint sampling showed
only a loopback listener for the owned recorder and no UDP endpoints. Graceful
console shutdown timed out; the guarded controller terminated its owned process.
Read-only OS inspection confirmed no remaining test process or listener. Existing
privacy evidence was preserved. The controller now refuses to start when the
foreground desktop is unavailable. A non-recording normal-user desktop probe
succeeded; the retry required fresh readiness. Smart text-PII model provisioning
was absent in the isolated account and regex-only coverage was reported; no
models were downloaded and no privacy gate was disabled.

The subsequent owner-approved normal-user retry ran from 07:47:04 to 07:48:06
UTC, with audio and keyboard/clipboard row persistence disabled, all three
monitors selected and Firefox/Excel exclusions retained. It saved 26 frames:
16 accessibility, three background OCR and seven no-safe-active-window privacy
placeholders. All 12 accessibility frames with a stable independently sampled
foreground owner matched their capture monitor; four near focus transitions
were ambiguous and are not claimed as independently verified. No identical
accessibility text occurred across different devices within two seconds.
The three background OCR frames carried no foreground app/title/URL/document
metadata or previous accessibility-element reference, and their 972 elements
were OCR sourced. Accessibility persisted 4,175 elements on the two admitted
monitors. The third monitor had only privacy placeholders, so positive UIA/OCR
capture there remains untested. No element-reference reuse occurred in this run;
the current-tree reference checks have unit-test coverage only.

SQLite `quick_check` returned `ok`. Health/authentication repeated 200/403/403/200.
OS sampling found the exact recorder's loopback-only listener and no UDP
endpoints; no deliberate outbound probe was run. Ctrl+C reached the recorder,
shutdown completed with exit code zero and no forced termination, and both
native inventory and read-only OS inspection found no remaining owned process
or test listener. Audio, password stimuli, image pixels, production release
performance and sustained recording were outside this check's scope.

Follow-up observations: Smart text-PII models were also missing for the normal
user, leaving regex-only reconciliation; image-PII processing was disabled.
UIA keyboard privacy initialization retried once and unknown/stale focus states
were suppressed safely; no keyboard/clipboard rows were persisted. One async
accessibility-reconciliation SQLite-lock warning occurred and reported retry.
At shutdown, 25 of 26 frames had a completed reconciliation marker; the final
frame, captured about two seconds before shutdown, remained unmarked. Capture
applies synchronous regex removal separately, so this observation does not
establish an unredacted disclosure. Review async worker shutdown/catch-up and
content-free backlog reporting before claiming final-tail reconciliation.

**Scoped result:** the two-monitor foreground UIA attribution and background OCR
checks support the monitor-association correction. They do not complete general
privacy validation or update the deployed production recorder. The failed first
attempt and both private evidence directories remain preserved.

## Persistent local deployment preparation, 2026-10-06

Added [deployment scripts](scripts/windows/deployment/README.md) for separate
release binaries and persistent recording data, with explicit scoped firewall
installation/restoration and opt-in login startup. They reuse the prepared
private WebView2 runtime and existing model stores; no Pi package is copied.
Runtime update checks use sizes/timestamps, not cryptographic tamper detection.
The app accepts an explicit pinned shared Pi runtime while mutable configuration,
chats and sessions stay under each recording root. Deployment enables only the
owned read-only recording API extension, with literal loopback URLs, bearer
authentication, bounded responses and no built-in shell/file tools. Ollama's
three executable paths join six app/runtime paths in the deployment scope.

Thirty-eight background synthetic PowerShell checks passed: parsing, local path
boundaries, data/runtime isolation, running-process update refusal, failed-stage
preservation, previous-version retention, changed runtime metadata, nine executable
scopes, conflicting/loopback-blocking rules, firewall inspection errors, shared
package identity/version/dependencies, broad-tool refusal and restoration after
runtime unavailability. Seven pure Rust path/tool/integrity tests and three
linked desktop package-integrity regressions passed. Fifteen mocked JavaScript
transport tests passed, including microsecond dates, cache bounds, pagination,
GET-only scope, secret omission and truncation. The installed MIT Pi 0.75.4 SDK
registered exactly one owned tool and executed it using fabricated fetch only.
No SDK implementation was copied; its package metadata, extension loader/type
contracts, extension guide and CLI argument handling were the scoped reference.
The non-mutating deployment plan passed. Windows PowerShell 5.1 execution was
blocked by that host's script policy; no policy was changed. Login registration,
real deployed GUI startup/shutdown, relocated resource loading and live firewall
validation remain untested. The `release-local` GUI build and full release build
both passed, each reusing 1080 external artifacts and rebuilding only one app
target. The unchanged recorder was not rebuilt. A non-launching deployment then
staged the release candidate, owned extension and manifest with separate empty
recording data, reusing the existing Pi/model/WebView2 stores. No capture, model
download, login registration or firewall mutation occurred. The owner must
install the nine rules before live preflight/startup; tool-enabled GUI retrieval
and shutdown against these new deployment paths remain untested.
The actual staged inventory passed 17,178 size/timestamp/link-boundary checks;
native metadata lookup reduced verification to 9.46 seconds. This surfaced and
fixed a second JSON-date conversion bug in the deployment manifest comparison;
a serialized timestamp regression now covers it. The deployed owned extension
matched the compiled source files; at preparation verification, the recording
directory was empty and contained no Pi package. Metadata matching is not tamper
certification.
The subsequent owner-run Windows PowerShell 5.1 firewall script stopped before
rule creation on a falsely missing long package path. Fixed native inspection
using extended Windows paths while keeping rule paths canonical. Forty-three
synthetic checks now pass, covering long paths and actual change/missing-file
refusal. Actual PowerShell 7 verification and a Windows PowerShell 5.1 native
metadata probe each checked 17,178 files with no mismatch. No firewall mutation,
redeployment or binary rebuild was performed during this correction.

## Local DigiTrack evidence exporter, 2026-10-06

Added [private API review scripts](scripts/windows/evidence-review/README.md)
for an explicit timezone-bearing, end-exclusive period. Per-modality JSON and an
escaped self-contained HTML view retain source references; retrieval failures,
budgets and unknown coverage are visible. No model/cloud call or raw media fetch
is made. Optional frame context and bounded prior notices support inspection,
without claiming an authoritative historical initial state or full snapshot.
Seventy-two synthetic assertions passed, including serialized JSON timestamps,
micro/nanosecond precision, meeting overlap, filtered empty-page advancement,
notice subdivision/saturation, metadata reconciliation, auth failure versus empty,
HTML escaping, secret omission and overwrite refusal. Tests found and fixed
PowerShell's automatic JSON-date conversion and a mock closure scope defect.
Proxy use and redirects are disabled. Comparisons preserve original timestamp
strings but have documented 100 ns precision limits. No captured contents were
read and live API/export compatibility remains untested. The optional
`-OpenReview` switch opens the generated local HTML after saving; script parsing
passed, but automatic browser opening was not exercised during preparation.

## DigiTrack API contract assessment, 2026-10-06

The [integration guide](docs/DIGITRACK_API_INTEGRATION.md) records a source-level
review of time-range evidence, timestamp/provenance fields, authentication and
privacy notices. The current API is usable for limited on-demand enrichment of
DigiTrack's own activity history; it is not a complete or snapshot-consistent
capture-history contract. Findings include missing historical coverage/state
intervals and store identity, capped notices without a cursor, meeting-start
filters instead of overlap selection, and timestamp-only offset pagination.
Accessibility `on_screen` search selects frames but returns combined frame text;
use source/visibility-filtered elements for explicitly visible text.

Canonical locked/offline engine library tests passed: seven privacy-notice,
seven search utility and eight timezone tests. No external/workspace rebuilds,
real capture reads, recording, firewall changes or runtime source edits occurred.
Router-level client integration and complete historical coverage remain untested.
Added nine fabricated JSON response examples and per-channel request targets,
including pagination, overlap and boundary handling. All JSON examples parsed;
they are illustrative contract data, not observations from a live recorder.

## Real Pi GUI attempt, 2026-10-06

**Latest result:** the third fresh, content-disabled `release-local` GUI run
completed two local arithmetic turns, persisted both correct replies in the GUI
chat and Pi session files under its native test root, and recorded zero tool
events. API health and 403/403/200 authentication passed. Native held handles
verified all three Bun workers and all three exact signed System32 console
helpers exited on tray quit. The generic monitor's console/attention flags were
preserved and independently reconciled, not ignored. Exit was zero, marker
`clean-v1`, and a final OS snapshot found no scoped GUI processes or API listeners.
All nine confirmed executable rules remained enforced; no restoration occurred.
The fixed outbound block/control checks and native socket evidence support only
their scoped result. The OS console host has no global block, and no packet trace
or tool-enabled/offline-guarantee claim is made.

The run found duplicated assistant reply text inside injected follow-up history.
Both direct and queued sends now use one production history builder. Forty
affected tests passed with regressions for mirrored text, legacy block-only rows,
deliberate repetition and preserved bounded tool context. Corrected frontend
compile/type/export, `release-local` desktop build and inert scope/model/block-control
preflight passed. The fresh, owner-authorized corrected-build GUI retest also
passed: the prior reply appeared exactly once in injected follow-up history,
four ordered messages and matching replies persisted in both stores, and zero
tool events appeared. The model returned correct fixed equations in code blocks
instead of plain numbers; exact-output instruction adherence failed. The initial
numeric-only checker rejection is preserved and reported, with correct-equation
assessment separated from the unchanged strict history assertion.
Tray quit again produced `clean-v1` and exit zero. Independent held-handle and OS
checks found all three Bun workers and three exact signed console hosts exited,
no scoped GUI processes/API listener, nine enforced rules unchanged, and zero
sampled established non-loopback connections. SQLite count-only inspection found
zero frames, audio chunks and non-notice input events. This was a content-disabled,
tool-free `release-local` check; crash/advisory/tool-enabled coverage remains open.
A background title request timed out before a later
successful title; the model returned correct numbers with unsolicited formatting.
Smart PII pack absence, safe UIA unavailable-state notices, startup item fetching
and a WebView shutdown warning remain known limitations. Other-RPC advisory,
managed Pi crash/restart, tool-enabled retrieval and production packaging remain
untested by this run. Earlier failures and evidence below are preserved.

**Future Pi test preparation, owner-requested:** replace repeated per-trial package
copies with one verified, versioned shared runtime supplied through an explicit,
validated path. Keep trial configuration, chats and session data isolated and add
isolation/integrity regressions. This migration is not implemented or validated;
the completed test is unchanged. Only after validated reuse may redundant,
inactive package copies be removed, with exact-target and non-use checks and all
trial logs, databases, chats, captures and evidence preserved. Active or uncertain
copies and whole trial directories must not be cleaned.

**Local cleanup, 2026-10-06:** the owner explicitly authorized removing the four
inactive completed-trial Pi package copies before shared reuse is implemented;
old trials will not be rerun or reproduced. Exact resolved targets, non-use,
clean-session markers and matching relative paths, sizes and modification times
were verified. The initial hash scan was stopped at the owner's request before
package deletion. Removed 68,616 package files (408,859,368 bytes); retained the
original provisioned runtime. Outside-package trial metadata remained unchanged,
including logs, databases, chats, captures and evidence. Shared-runtime reuse and
its isolation/integrity regressions remain outstanding for future Pi trials.
Six redundant staged model files (708,083,986 bytes) were also removed after
matching the active canonical models; those models and the transfer script remain.
Model comparison had already completed before the no-hashing instruction.
Future trials must reuse canonical model stores rather than duplicate weights.
At the owner's subsequent request, the retired WebView runtime was removed:
917 files (902,728,552 bytes), with matching path/size/timestamp metadata and no
active process references. The current runtime's metadata remained unchanged;
the retired manifest and tools were preserved. No hashes were calculated.
No capture, firewall change, commit or publication was part of this cleanup.

The first provisioned, tool-free GUI conversation attempt failed in the renderer:
the home page called `includes` on a missing `disabledShortcuts` setting. Partial
settings snapshots are now normalized on load and change events, preserving
explicit preferences. A provider-level regression exercises both paths. The
complete frontend Vitest suite passed 436 tests in 46 files; the desktop check
and frontend export/type check passed. A known `unpdf` bundler warning remains.

Source inspection also found settings/chat/Pi work-directory paths bypassing the
native test data root and a calendar publisher starting in the synthetic mode.
The affected renderer paths now use the native app store directory, fail closed
if it is unavailable, and the tool-free mode skips skill installation and calendar
publishing. Existing global files were not inspected, moved or removed. An
explicit recording-directory preference remains separate from the app store root.

The failed GUI attempt passed the 403/403/200 bearer matrix and disabled-capture
health checks. Tray quit produced `clean-v1` and exit zero; the native final audit
and a separate OS inspection found no remaining scoped processes or API endpoints.
The 25 ms monitor recorded three System32 console hosts. A supplementary
held-handle observer failed while replacing its evidence file, so full helper
identity/lifetime validation was not established. A retry observer uses bounded
sharing retries, writes only changed evidence, and checks GUI creation identity;
its live behavior was still pending then. The console host has no global firewall
block; endpoint snapshots are not packet tracing.

The visible **report crash** button only opens a local dialog containing the
error message. It sends nothing and does not open a website. It was traced in
source, not clicked. GUI replies/persistence and complete helper lifetime were
pending then; the other-RPC advisory and managed crash/restart still remain open. The
nine owner-installed executable rules remain in place; no restoration ran.

The second fresh retry stopped before Pi prompts because the renderer's new
absolute-path check required a Tauri command absent from the minimal ACL. That
check now runs locally without path IPC; a regression models the denied command
and verifies it is never called. All 37 affected directory/settings/chat tests
passed. Source preparation also found chat-file access under an isolated app root
needed a dynamic filesystem grant. Setup now grants only its `chats` and
`pi-chat` folders. GUI persistence through those grants was still pending then.
The second run independently passed disabled-capture health, loopback listener,
403/403/200 auth, `clean-v1`, exit zero and OS cleanup; no Pi/console child started.
Calendar publishing was absent. No GUI Pi success is claimed from this attempt.

The owner-requested label change is implemented: both crash boundaries use
**view crash details**, other local diagnostic actions use **view error details**,
and the dialog title is **diagnostic details**, stating that nothing is submitted.
The behaviour remains local. Updated-label visual testing is separate.

## Established results

| Area | Bounded result | Limit |
|---|---|---|
| Windows screen/UI | WGC across three displays, UIA trees, Windows OCR and SQLite writes passed | Not every display/app/provider combination |
| Local API | /health passed; missing/wrong/valid bearer requests gave 403/403/200; tested listener was IPv4 loopback | Protected localhost requests still require authentication |
| Local transcription | Microphone and system-output capture, Parakeet transcription, known-phrase search and transcript persistence across restart passed; a fresh current-build partial-buffer run retained its fixed final-tail marker and found it after process restart | Not a full-passage accuracy, diarization-quality, every-device or same-process restart benchmark |
| Native privacy | Synthetic password markers absent in inspected text/log fields; foreground/background title exclusions and other-monitor fixture controls passed | Browser/custom UIA controls and race boundaries remain open |
| Input switches | Disabled keyboard/clipboard switches produced no input-content rows during synthetic stimuli | Screen/UIA/OCR may still see ordinary displayed text |
| Audio shutdown | A fresh 13.87 s selected-output partial chunk retained both fixed markers; authenticated search found them after a distinct process restart and found a separate control in a new chunk; both shutdowns were clean | Active-meeting shutdown, same-process restart and every device are not covered |
| Lock/unlock | Audio-disabled real transition passed; a later audio-enabled day-to-day run recorded one 10,770.1 s privacy pause with zero frame or audio-chunk counter advances inside its sampled locked interval, then automatic WGC/audio recovery | Counters and fixed notices were inspected, not captured content; this is not every-pixel proof |
| Safe lock notices | Fixed unlocked/desktop-unavailable/locked reasons persisted through timeline API and local logs; clean stop with no owned processes remaining | Packaged desktop timeline was not visually exercised in this run |
| Synthetic pixel redaction | A fresh gated live route check persisted fixed synthetic OCR geometry, changed 100% of the PII ROI while retaining 2.78% of its contrast, preserved ordinary/sentinel controls, returned a source-free missing-OCR placeholder, enforced 403/403/200 bearer behavior and cleaned up | Fixed supplied geometry only; OCR recognition, real-screen content, general PII accuracy and optional RF-DETR detection remain unverified |
| Synthetic DRM | Fresh gated run observed 28 protected-phase samples, retained before/after transcription controls and kept the protected audio/capture markers at zero through recovery; authentication, SQLite and cleanup passed | Synthetic fixture identity and aggregate markers only; real protected media and provider diversity remain untested |
| OS firewall | Exact recorder/media paths had outbound block rules; the fixed no-payload `screenpipe.exe` IPv4 TCP diagnostic was denied while an unscoped control handshake succeeded; helper IPv4/IPv6 localhost access worked | External IPv6 route unavailable; UDP/drop-trace coverage and closeout incomplete |
| Published checkout | Clean offline release build, CLI help/doctor and nine event tests passed; fresh gated runs wrote 15 distinct snapshots, three accessibility-tree frames and Windows Native OCR text, persisted and found both selected-USB-output audio controls, passed scoped browser and native password/exclusion checks, and passed the fixed-geometry authenticated pixel route; SQLite checks and main capture/audio shutdowns passed | OCR-recognized live pixel redaction, arbitrary browser/clipboard providers, real DRM, full audio accuracy and every-device behavior were not exercised; the separate vision-disabled OCR restart required forced shutdown after its watched-process signal |

The final lock result's SHA-256 was
`A82FA50F5DD29402319997CEB75EAD9E70DC6FDC03CF663F86907B2CB1AE0F89`.
Its tested recorder SHA-256 was
`26578A85C37C9D90AC85E84DC4F8BCA9FBB3CA7E46B733361113BEB8182AF0B7`.
These identify historical artifacts, not a claim that a new checkout/build has
been tested. Original incomplete runs were retained. Harness repairs included
fresh search-cache bounds, bounded unknown desktop transitions, serialized
fixture commands, safe exception diagnostics and phase evidence checkpoints.

## Long locked day-to-day trial, 2026-09-21

A 12,166.2-second private run remained locked for one 10,770.1-second interval.
The content-free audit showed zero frame and audio-chunk counter advances inside
the sampled locked interval. Fixed notices recorded secure-desktop/lock entry,
discarded UI/audio work and unlock; WGC and both selected audio streams rebuilt
automatically. After unlock the current process reached 519 captured and 519
database-written frames, 44 audio chunks, seven VAD-positive chunks and 18
completed/inserted transcriptions. No transcript, captured text, image, audio,
clipboard or keyboard value was inspected.

Reported frame drops, pipeline stalls, update failures, transcription errors,
queue capacity/loss notices, persistence degradation, audio-shutdown degradation
and confirmed/possible delivery loss were all zero. Shutdown logged its clean
completion, no panic log was created and the final exact-path inventory found no
recorder, FFmpeg or FFprobe process. Three audio timing-gap warnings were handled
by bounded silence insertion; this result does not establish gap-free audio.

The run retained six source-free active-window acquisition placeholders and four
unresolved frame-link TTL expiries. These remain data-availability warnings, not
evidence of sensitive disclosure. Thirty-six intermittent unavailable UIA
password-state checks failed closed by suppressing keyboard/clipboard content.
The optional smart text-PII pack remained absent, so regex-only reconciliation
continued with its existing reduced-coverage warning.

The audit also exposed false/noisy diagnostics. Local wall time was labelled UTC,
rolling files contained ANSI escapes, any fresh batch-transcription backlog made
`/health` degraded, and an intentional lock pause eventually made audio appear
stale. The launcher missed a real clean-shutdown marker for the same log-format
reason. Source changes now use actual UTC and plain rolling logs, treat only the
existing bounded backlog-stall condition as degraded, keep known privacy pauses
healthy while exposing `transcription_paused`, persist a content-free final trial
summary and split future TTL expiries by direction. Per-frame Basic PII success
and negative meeting scans moved to DEBUG; state changes and failures stay visible.
The repaired tree passed 558 engine tests with two ignored, all 181 audio tests,
the separate rolling-log regression, all 23 capture tests, Rust formatting,
PowerShell parsing and a locked offline optimized build. Focused tests now cover fresh
batch backlog, privacy-paused audio without hiding hard queue/database failures,
actual UTC/plain file-log formatting, per-run log offsets, lock-interval counter
plateaus, ANSI shutdown parsing, failure classification and loss counts. The
non-recording synthetic trial-status regression passed. The exact rebuilt
executable (`D445B05CC5E8B5A5C06C765D9C0D81942D4D3BE2D0F3695D89B6322BE75E0AB3`)
passed its six-model check and the existing-rule trial preflight with recording
disabled. The manual run below verified healthy privacy-paused audio, ordinary
fresh backlogs, plain UTC logs and final-summary creation while exposing further
fresh-directory and silent-audio diagnostic defects.

## Manual day-to-day trial, 2026-09-22

A fresh private 1,455.5-second run produced 47 content-free operational samples.
The final sample reported healthy frame and audio states, 823 captured and 823
database-written frames, zero frame drops/stalls/link expiries/update failures,
44 audio chunks, four VAD-positive chunks and three completed/inserted
transcriptions with zero transcription errors. Two pending transcription
segments were reported by the last sample roughly 30 seconds before shutdown;
no captured database content was inspected to infer their later disposition.
Although the final sample was healthy, 32 of 47 samples were degraded and 31
reported stale audio. Numeric correlation showed that chunks continued arriving
about every 31 seconds and VAD rejected almost all of them as silence. The health
clock incorrectly followed transcript database writes instead of this active
consumer heartbeat.

One 60.2-second lock interval had zero frame and audio-chunk counter advances
inside its sampled window. Unlock rebuilt the selected audio streams and capture
resumed. The launcher and corrected log scan both found clean shutdown, exit code
zero, no panic file, no persistence/audio-shutdown degradation, no confirmed or
possible delivery loss and no remaining recorder/media process.

The run recorded no acquisition-failure placeholders or unclassified errors.
All 829 warnings belonged to known fixed categories: 724 excluded-foreground,
nine excluded-background, 23 no-safe-window, 53 fail-closed unavailable-password-
state suppressions, 15 bounded audio timing gaps, four expected unlock audio
recovery notices and one optional smart-PII reduced-coverage notice. No captured
pixels, text, transcripts, audio, input values, titles, URLs or device names were
read for this audit.

This fresh directory exposed three diagnostics defects. An empty v2 log-offset map
was mistaken for the legacy local-clock format, hiding the lock and shutdown
lines from the generated summary. Version-based parsing and a fresh-directory
regression now fix that case. Comparer-only visual probes also reset the logged
capture state between persisted exclusion placeholders, causing hundreds of
duplicate transition warnings. Probe observations no longer mutate the persisted
transition tracker; a focused regression covers that sequence. A live rerun is
still required to measure the resulting warning reduction. The audio consumer
now advances its existing attempt heartbeat on every received chunk, and health
uses that heartbeat as well as transcript writes. Focused metrics and health
tests cover silent-but-active capture; live confirmation remains outstanding.

## Long manual day-to-day trial, 2026-09-23 to 2026-09-24

A private 8,581-second run produced 277 content-free operational samples. The
audit counted 4,405 captured and database-written frames, 521 UI events and 285
audio chunks. Five chunks passed VAD, nine current-process transcriptions were
completed and inserted, and 205 durable untranscribed segments were reconciled
over 44 sweeps. The final pre-shutdown sample still reported 29 pending segments.
One 798.2-second sampled lock interval had zero frame and audio counter advances.
All 277 API samples were reachable and authenticated. No captured pixels, text,
audio, transcripts, input values, titles, URLs or device names were inspected.

Shutdown did not complete. The log recorded an audio consumer drain timeout and
four unconfirmed recording deliveries; the recorder returned an error instead of
writing its clean-shutdown marker. The old audit used only its final pre-shutdown
health sample and incorrectly reported no audio shutdown degradation or possible
loss. The audit now merges fixed post-sample shutdown and delivery notices, and a
synthetic regression reproduces this ordering. The launcher also gives an
interrupted native process a nonzero inferred exit when no fresh clean marker
exists, instead of serializing an ambiguous null.

Source review located the shutdown delay: completion of an audio session ran the
entire durable transcription backlog inline on the ordered raw-audio persistence
consumer. Reconciliation now runs only on the separate recoverable worker and
receives an immediate wake signal. Shutdown bounds and aborts that worker without
misclassifying already durable segments as lost raw audio. The ordered consumer
remains responsible for confirming raw-audio persistence. Deterministic audio
tests cover the wake and bounded-stop paths; a fresh live shutdown with a backlog
is still required.

The run retained six safe acquisition placeholders: five active-window failures
and one initial privacy-evaluation failure. It also recorded 13 frame-link TTL
expiries, split as seven events without frames and six frames without events.
Windows active-window capture now retries one complete privacy-safe acquisition
after a transient acquisition failure, without retrying or weakening a redaction
decision. Capture drops are classified in the linker, and UI batches deliberately
discarded by privacy or database admission now terminally resolve their frame
correlations. New health and audit fields separate known capture drops from
unexplained TTL expiry. Live confirmation remains required.

The log contained 333 fail-closed unavailable-password-state warnings, 44 bounded
audio timing-gap warnings and two bounded health-computation timeouts. UIA still
suppresses keyboard and clipboard content immediately whenever password state is
unknown, but rapid probe-state flaps are now aggregated into bounded warnings.
A separate fixed diagnostic counts actual content events suppressed by the
password-field gate, including known password focus and fail-closed unknown state.
The next live run must confirm the reduced warning rate and the new suppression
counter without examining content.

## Unsigned desktop GUI acceptance, 2026-10-02

An unsigned Windows desktop build ran for 858.1 seconds against a fresh private
store, an authenticated loopback server on a non-default port and five exact-path
outbound firewall rules. A private WebView2 runtime avoided applying the trial
rule to the machine-wide WebView2 installation. Before capture, one fixed
no-payload TCP attempt from the exact GUI executable was blocked while an
unscoped control reached the same IPv4 endpoint. During the run the GUI process
tree had zero observed established non-loopback TCP connections, zero bound
non-loopback UDP endpoints and one IPv4 loopback API listener. The final
read-only inspection found no tested GUI/media/WebView2 process and no endpoint
on the trial port. This is bounded OS endpoint and one-attempt IPv4 evidence,
not packet-drop tracing, routed IPv6 or UDP proof.

The active recorder configuration matched all expected booleans and exclusion
counts: basic and asynchronous text redaction, DRM pause, keyboard and clipboard
capture, event triggers, all monitors and system-default audio were active.
Missing, wrong and valid bearer credentials returned 403/403/200. The final
content-free sample reported 257 captured and database-written frames, zero
drops, stalls, frame-link expiry or update failures, and 163 linked UI events.
A controlled ordinary input marker persisted once, three clipboard events were
present, and 160 UI events had been inserted at the controlled checkpoint. Five
OCR rows existed, but the controlled screen-text marker had zero OCR matches and
the unified elements table had zero UIA/OCR rows. This run therefore passed WGC,
input and SQLite persistence but did not establish current-GUI UIA/screen-text
capture. No arbitrary captured content was inspected.

Both default audio directions started, local Parakeet loaded, and one fixed
spoken phrase passed VAD, completed transcription, was inserted and matched the
allowlisted phrase query. There were zero transcription errors. The run also
included one 89-second lock interval with zero sampled frame or audio advances;
capture and both audio directions recovered automatically after unlock. Shutdown
returned zero, emitted the fixed completion marker and reported clean vision,
UI-event, redaction and audio-worker completion with no confirmed or possible
delivery loss. The last pre-shutdown sample still reported three durable pending
segments, so this run is not a separate final-tail recovery proof.

The packaged timeline first displayed a connection error against the fresh
store, then loaded when retried several minutes later. Logs showed repeated
WebSocket failures using port 3030 while the test server used its configured
non-default port, followed later by rejected duplicated `data/data` media asset
paths and high-volume frame-navigation errors. An empty or still-populating
timeline may also contribute to the first message; cause is not yet established.
Reproduce the startup timing, dynamic-port WebSocket selection and media asset
path/scope independently before changing product behavior.

The process inventory also observed short-lived Windows PowerShell and conhost
descendants. Source review ties these to local installed-application/icon lookup
commands; their commands enumerate files and Appx packages and do not request
network access. They were not firewall-scoped because those shared system paths
would affect unrelated processes. No endpoint was observed for them, but the
sampling cannot exclude every transient packet; strict all-descendant firewall
proof remains incomplete. The first monitor revision also took 131-159 seconds
between API samples because it repeated expensive CIM and endpoint enumeration
30 times. It now uses process-scoped endpoint queries and a 30-second wall-clock
deadline; its PowerShell and synthetic report regressions pass, but live cadence
confirmation remains open.

The next short GUI attempt passed the fixed acquisition checks before its UI was
stopped: 40 WGC frames reached SQLite, the fixed UIA and OCR controls were each
observed twice, bearer checks returned 403/403/200, and the API listener and
sampled endpoints stayed loopback-only. The timeline later became unresponsive.
Source/evidence correlation found that the reused WebView2 profile had loaded
cached media references from an earlier data store; asset-scope rejection then
produced a high-volume error loop. The process tree also contained short-lived
`setx.exe`, `where.exe` and `conhost.exe` helpers. No endpoint was observed for
those helpers. The owner directed a forced stop, so this attempt did not pass
clean shutdown and cannot close GUI acceptance.

The repaired candidate namespaces timeline caches with an opaque digest of the
active canonical data directory, waits for active API configuration before cache
access and uses a fresh WebView2 profile for each trial. It removes startup
`setx` and replaces `where.exe` path lookup with in-process `PATH` enumeration.
The optimized frontend build, TypeScript validation, 408 Vitest tests, 150 Bun
tests, the content-free GUI harness regression, process-monitor self-test, Rust
formatting and a warning-free locked/offline `release-dev` desktop build passed.
The desktop test cache was moved to the ignored repository-level
`target\desktop-tests` directory and stale moved-cache build-script state was
regenerated. The locked/offline Visual Studio environment then completed the
linked build: both occupied/released port tests and all three Windows
opener-classification tests passed. A fresh interactive run remains required; no
recording or firewall change was made for this repaired candidate.

## Issue register

| ID | Current state / next check |
|---|---|
| SW-V01 | Native foreground DRM policy repaired in source; scoped synthetic Chrome allowed/password/excluded-host transitions passed. Sustained real DRM/audio recovery and broader background/other-monitor transitions remain incomplete. No protected playback bypass. |
| SW-V02 | Explicit audio selection repaired; selected-output live regression passed. Broader fresh/persisted microphone-only, defaults, disable-audio and device changes still need coverage. |
| SW-V03 | **Repaired, regression-tested and scoped live-checked:** earlier runs had two unexpected WGC acquisition failures. The 2026-09-23/24 run retained five active-window and one initial-privacy safe placeholder and later recovered. Windows capture now makes one bounded retry only after an acquisition failure; it never retries a redaction result. The 2026-10-01 native privacy run completed with zero acquisition-failure placeholders. This single clean run does not reproduce the former OS failure. |
| SW-V04 | Microphone transcript rows/phrase hits passed, complete passage accuracy and retention did not. Distinguish ASR substitutions, VAD rejection and actual loss. |
| SW-V05 | Earlier DRM audio tests lacked positive before/after controls; they cannot establish suppression. Retry only with working controls. |
| SW-V06 | Scoped live clipboard evidence passed: an ordinary fixed marker produced three positive rows, the password-phase secret marker produced zero rows, three clipboard UI events were present, and opaque clipboard restoration followed verified recorder stop. Arbitrary providers, applications, formats and race timing remain open. |
| SW-V07 | **Repaired, regression-tested and scoped live-checked:** the orphan lower-level UIA tree producer remains disabled while paired UIA capture and password/focus/input checks stay active. Multi-monitor duplicates are deduplicated. The 2026-09-23/24 run produced 13 TTL expiries. Capture drops now classify their linked event halves, and privacy/database-rejected UI batches terminally resolve their linked frames. The 2026-10-01 native privacy run logged zero unexplained frame-link TTL warnings. Real pressure and longer runs remain open. |
| SW-V08 | Fixture focus/equality limitations addressed with OS identity and stimulus acknowledgements; continue using these guards. |
| SW-V09 | Windows locked-state detection repaired and already-locked/audio-disabled transitions passed. A later audio-enabled run showed a roughly three-hour sampled frame/audio plateau and automatic WGC/input/output recovery after unlock. Broader repeated-lock, DRM and device-change recovery remain open. |
| SW-V10 | General event pressure/recovery/subscriber-loss reporting implemented; 28-event-suite tests passed. Real overload/soak remains open; delivery counts are not unique lost database rows. |
| SW-V11 | **Repaired, regression-tested and partially live-checked:** a 2026-09-23/24 shutdown timed out because session completion ran durable-backlog reconciliation inline on the ordered raw-audio consumer, leaving four raw-audio deliveries unconfirmed. Reconciliation now runs only on its separately bounded, explicitly woken worker. The 2026-10-01 selected-output run stopped cleanly on its first attempt with no shutdown degradation or delivery-loss notice, but it did not deliberately force a durable backlog. A live forced-backlog shutdown, pending recovery, active meeting and same-process restart remain required. |
| SW-V12 | Short stimulus/first-chunk mismatch corrected in preparation; bounded later selected-output tests passed. |
| SW-V13 | Deterministic broadcast-lag integration test repaired; all three locked offline Cargo tests passed. |
| SW-V14 | Nested Windows UIA exclusion gap repaired; scoped silent native privacy retest passed. Broader exclusion variants remain open. |
| SW-V15 | Harness capture-worker readiness race repaired; selected-output live retest passed. |
| SW-V16 | Duplicate lock monitors prevented with one process worker and serialized probes; synthetic tests passed. Repeated live desktop server lifecycle remains open. |
| SW-V17 | **Repaired and live-checked:** partial audio buffer splitting/swallowed final-delivery failure passed deterministic tests and a fresh current-build stop/restart run. The final zero-overlap flush produced one 13.87-second chunk containing both fixed markers; both remained searchable after a distinct process restart. |
| SW-V18 | Typed near-capacity, recovery, confirmed-loss and possible-loss reporting now covers device capture, recording, transcription-result, meeting-tap, meeting-provider, meeting-final and meeting-persistence queues. Fixed content-free notices reach local logs, the general activity timeline and `/capture-events`; deterministic event/audio/engine tests passed. Real overload/soak and the packaged visual timeline remain open. Counts describe queue deliveries, not unique lost database rows. |
| SW-V19 | Audio privacy-transition compensation now covers raw chunk rows/files, combined chunk/transcript/overlap writes, live and reconciled diarization runs/segments, and meeting transcript segments while retaining the database write guard through the stale-generation check and exact cleanup. Deterministic durable-state tests and the full database/audio suites passed. This does not cover the separate speaker-identity mutation in SW-V20 or establish universal transition safety. |
| SW-V20 | **Open, source-review finding:** speaker matching can create a speaker, add an embedding or update a shared speaker centroid while a privacy generation changes. Safely reversing a shared identity requires transactional before-images and ownership-aware compensation; deleting a pre-existing/shared speaker would be unsafe. |
| SW-V21 | Model inspection distinguishes missing, wrong-type and access failures; warnings are transition-deduplicated; `/health` marks requested-but-unavailable transcription; and the trial refuses to record unless the exact executable verifies the local pack. A live post-fix run completed and inserted 18 current-process transcriptions with zero transcription errors; content and accuracy were not inspected. |
| SW-V22 | The same trial had one post-capture privacy-evaluation failure; it persisted a visible safe placeholder and recovered on the next observed frame. No sensitive content was inspected and the generic failure stage does not identify the transient OS cause. Retain as an open reproducibility/observability warning; do not weaken the fail-closed behavior. |
| SW-V23 | The optional smart text-PII model was absent and regex-only reconciliation remained active. Its published CC BY-NC 4.0 license is separate from this MIT repository, so it was not silently provisioned for this Digiwise-associated workflow. Reduced coverage is now explicit in the log and setup guide; neither regex nor AI redaction is a privacy guarantee. |
| SW-V24 | **Repaired, regression-tested, rebuilt and live-checked:** `/health` treated any fresh batch backlog and expected privacy-paused audio staleness as degradation. It now uses the existing bounded backlog-stall predicate, treats a known privacy pause like the vision gate and exposes `transcription_paused`. Two samples during the 2026-09-22 lock pause remained healthy with unchanged frame/audio counters. Focused tests also ensure a pause cannot hide confirmed queue/database failures. |
| SW-V25 | **Repaired, regression-tested and rebuilt; fresh-directory parser rerun pending:** rolling log timestamps now use UTC when suffixed `Z`, file logs omit ANSI, shutdown scanning uses per-run byte offsets, and the launcher writes a content-free final summary. The 2026-09-22 run verified plain UTC logs and summary creation but exposed SW-V26. The Rust file-format test and non-recording synthetic status test cover the corrected parsing paths. Existing legacy runs remain readable. |
| SW-V26 | **Repaired, regression-tested and rebuilt; live check pending:** the fresh 2026-09-22 trial had an empty v2 offset map, which the status script misclassified as legacy and therefore omitted UTC lock/shutdown lines. Launch schema now selects legacy parsing, and the synthetic test covers both non-empty and empty v2 offset maps. |
| SW-V27 | **Repaired, regression-tested and rebuilt; live check pending:** comparer-only visual probes repeatedly reset persisted Windows capture transition state, producing 724 excluded-foreground warnings in one 24-minute run. Probe results no longer mutate or log the persisted state; actual persisted privacy and failure transitions remain visible. |
| SW-V28 | **Repaired, regression-tested and rebuilt; live check pending:** 31 samples reported stale audio while chunks continued arriving and were VAD-rejected as silence. Received chunks now advance the intended consumer/transcription-attempt heartbeat, and `/health` accepts a recent heartbeat without requiring recognized speech or a database insert. |
| SW-V29 | **Repaired and regression-tested; live check pending:** the trial summary previously ignored shutdown failures and delivery-loss notices written after the final health sample. It now merges fixed post-sample diagnostics, reports the exact safe reason codes, and treats a missing clean marker plus null native exit status as failure. |
| SW-V30 | **Repaired, regression-tested and full-application live-checked:** UIA password-state probe flapping produced 333 repetitive warnings. Fail-closed suppression remains immediate, while state-unavailable warnings are bounded and aggregated. A real-hook/real-UIA crate regression exercised two fixed ordinary/password cycles: both ordinary markers were delivered, both password markers remained absent, and all 14 characters in each password phase incremented the unavailable-decision suppression count. The corrected full-application run persisted one ordinary keyboard control, zero password typing or password clipboard markers, and 23 safe suppression notices; authentication, SQLite integrity, clipboard restoration and clean process shutdown passed. Arbitrary providers and all race timings remain untested. |
| SW-V31 | **Repaired, regression-tested and scoped live-checked:** active IPC remains authoritative over persisted port hydration; media uses the configured final directory and active recursive asset scope. After an earlier run reused stale media paths and became unresponsive, cache keys gained an opaque active-data-directory namespace, cache loading began waiting for active API configuration and every trial received a fresh WebView2 profile. In the fresh follow-up, the owner loaded Timeline without the prior connection error, the recorder wrote 395/395 captured/database frames, and shutdown was clean. The visual check did not inspect arbitrary captured content or establish every media/cache path. |
| SW-V32 | **Repaired, regression-tested and scoped live-checked:** asynchronous text reconciliation preserves sanitized accessibility structure only for byte-identical output and still clears derivatives fail-closed when stronger redaction changes text. In the short GUI follow-up, both fixed public UIA and OCR controls were observed twice while 40 WGC frames reached SQLite. This establishes the allowlisted fixture on that build, not general OCR recognition or accessibility-provider coverage. |
| SW-V33 | **Repaired, regression-tested and scoped live-checked:** icon discovery no longer launches PowerShell, startup no longer invokes `setx`, and Pi/FFprobe lookup enumerates `PATH` in-process instead of launching `where.exe`. The fresh follow-up process monitor took 5,048 snapshots at 25 ms, classified eight expected WebView descendants and observed zero unexpected shell starts. Sampled non-loopback TCP/UDP endpoints were zero, shutdown was clean and no scoped process remained. This does not establish unsampled packet behavior or a provisioned Pi child-process scope. |
| SW-V34 | **Production hardening repaired, built and regression-tested:** full startup no longer shell-discovers or forcibly terminates a process that owns the configured API port; an in-process loopback bind waits only for the app's prior socket release and otherwise fails with a safe diagnostic. Windows path/URI opening no longer uses `cmd.exe`; it requires an absolute local path or explicitly allowlisted `shell:AppsFolder`/`ms-settings` URI and uses the native opener. Source-level harness regressions, formatting and a warning-free optimized build passed. Both linked occupied/released port tests and all three linked opener-classification tests passed in the locked/offline Visual Studio environment using the repository-local desktop test cache. |
| SW-V35 | **Repaired, regression-tested and optimized-build checked; visual confirmation pending:** capture placeholders previously exposed only generic redaction/failure labels. Windows records now persist one of eight fixed safe markers and Timeline maps only exact allowlisted markers to content-free explanations for active-window-only masking, exclusion/focus policy decisions and acquisition/privacy-check failures. Focused Rust and Vitest coverage and the combined `release-dev` build passed. No window title, URL or captured value is included, and the reason category does not claim that specific displayed content was sensitive. |
| SW-V36 | **Setup helper regression-tested and owner live-copy checked:** missing Pi prepares an embedded standalone helper under the active data directory and displays an absolute PowerShell-quoted command. A checkout is no longer required. Six isolated Rust tests, the linked desktop recovery-message test and a synthetic provisioning test passed, including conflicting-file preservation and junction refusal. On Oct 5 the owner verified complete command copying, selectable instructions, 15-second persistence and explicit dismissal in the pinned `release-local` GUI under verified firewall scope. The copied command was not run. Real package acquisition, AI-provider provisioning, installer behavior and Pi execution remain separate and untested. |
| SW-V37 | **Banner and Pi copy defects repaired, regression-tested and owner visually confirmed:** the safe reason now has its own row above the measured media viewport. The owner confirmed no image/banner overlap and successful Pi command copying, selection, persistence and dismissal in the Oct 5 `release-local` retest. Nine focused frontend tests and TypeScript/export checks had passed. Tray quit returned zero, left a clean marker and no scoped process or active listener; no unexpected shell helper was observed. A separate controls overlay partly obscured the bottom Recording status label; SW-V40 tracks its structural repair and subsequent owner visual confirmation. Native Pi inventory remains advisory and never kills unknown processes. |
| SW-V38 | **Background tested; scoped full-GUI interruption/restart passed:** a per-directory OS-locked marker distinguishes clean and interrupted sessions. The Oct 5 release-local check preserved an active marker after deliberate interruption, persisted the fixed recovery notice on restart, and ended with owner-confirmed timeline text, tray exit zero and a clean marker (SW-V42). Known cleanup failure or exit during resource startup leaves it active; further startups are refused once quitting begins. Unknown bytes/unsafe links are preserved and stop startup. Windows Job containment has module coverage; real Pi descendants were not exercised by this GUI run. Existing SQLite/audio recovery remains separate; pre-marker sessions and CLI lifecycle tracking are not covered. |
| SW-V39 | **Trial-monitor reporting repaired; targeted regression passed:** PowerShell JSON date decoding caused culture-formatted notice queries to return 400, and post-exit `TIME_WAIT` entries were incorrectly flagged as active endpoints. UTC RFC3339 normalization restored the live safe-notice query; active endpoint filtering retains live/unknown states and reports closed remnants separately. The synthetic GUI harness passed in PowerShell 7; Windows PowerShell 5.1 script execution was policy-blocked and its policy was preserved. Historical samples remain intact. The retest also recorded one unexplained frame-link expiry requiring a separate content-free investigation; no captured payload was inspected to diagnose it. |
| SW-V40 | **Filter-column overflow repaired and owner visually confirmed:** the bottom-inset placement could let a tall controls column escape above the slider and cover the preceding Recording status row. The production viewport now anchors at the slider top and scrolls within 60 pixels. Six rendered-component regressions passed for empty/short/tall parent layouts. The owner confirmed the Recording status label looked good in the last Oct 5 GUI recovery run. The visual follow-up is complete for that layout; content capture was disabled, so broader recorded-media layouts are not claimed as tested. |
| SW-V41 | **Correlation-delivery observability added; expiry cause unresolved:** all identified nonblocking linker sends now distinguish full/closed outcomes for four fixed message classes, with count-only health fields and bounded fixed warnings. Sixteen focused linker tests passed, including reverse-order discard and actual full/closed/success sends; trial-status regression covers all eight failure counters before expiry and older builds without the fields. Correlation failure does not itself prove an activity row was lost. No live reproduction or cause of the earlier single unexplained orphan is claimed. |
| SW-V42 | **Controlled GUI recovery passed, with content disabled:** the Oct 5 pinned release-local run used a fresh isolated directory and unique nonmatching UI filter. Deliberate exact-process interruption left the active marker; launcher/monitor completion preceded a single verified restart. The token, controlled settings and initial SQLite notice survived. Exactly one fixed recovery notice persisted, the owner confirmed it in Timeline, and tray quit returned zero/clean-v1. Both phases passed 403/403/200 authentication, with no sampled non-loopback endpoint, unscoped helper or leftover scoped process; independent final OS inspection confirmed no scoped process or active API endpoint. Read-only aggregate checks found zero content rows and final SQLite quick_check passed. A disabled-health-section harness assumption was corrected during the same attempt without changing app/capture settings; 83 PowerShell regression groups and one Python read-only helper regression passed. Summary attention status remains for known UIA/PII/startup/exit warnings; no panic, notice persistence degradation or delivery loss was reported. Firewall rules remain installed. Real Pi, acquisition/audio crash tails and production-release claims remain separate; the owner subsequently confirmed the Recording status label (SW-V40). |

| SW-V44 | **Open, confirmed in source and on a production installation:** the live transcription path writes a constant `offset_index` for every segment of a capture chunk (`crates/screenpipe-audio/src/transcription/transcription_result.rs` passes a literal `0`), while the reconciliation path enumerates it per segment (`crates/screenpipe-db/src/db.rs`). The two writers disagree and the API publishes the field, so `(audio_chunk_id, offset_index)` is not a segment identity: one chunk of continuous speech produces many segments sharing it, and `timestamp` is shared the same way. A consumer that deduplicates on either discards most of the transcript of an active conversation with no error, empty result or notice. `3527afec2` removed that collapse from this repository's own audio search and added `transcription_id`, but left the published field meaningless, and the integration guide previously advised deduplication without naming an identity. Fix: populate `offset_index` per segment on the live path, or stop returning it and make `transcription_id` the sole published identity; a migration cannot repair already-stored rows, so retrieval must not depend on historical values. Needs a regression asserting distinct identities for several segments of one chunk through the database, `/search` and the exporter. The guide now carries the caution ([audio segment identity](docs/DIGITRACK_API_INTEGRATION.md)). Retrieval, not capture or transcription, is the loss path in the observed case; evidence in `.local/maintainer-notes/audio-retrieval-client-findings-20261019.md`. |
| SW-V45 | **Open, observed on a production installation:** system/output audio capture stopped delivering callbacks and did not resume for over four hours, across repeated restarts, while the device-recovery monitor reported the device restored on each cycle without verifying that callbacks resumed. Only repeated informational no-callback notices were raised, so an authenticated consumer sees a healthy recorder while one side of a conversation is absent. Separately, each content-protection gate transition stops and restarts the output device, and the recovery monitor races that restart, producing a multi-minute flap at roughly two-second intervals before the stream settles; a short span of system audio is lost at each transition, and one such transition truncated the tail of a recorded meeting permanently. Fix: make recovery success conditional on observed callbacks rather than on a device starting, back off instead of flapping, and latch a bounded degraded notice once a stall exceeds a duration threshold. Extends the known no-callback interpretation mismatch ([computer audio output gaps](docs/RECORDING_STATUS_UI.md)). Related: SW-V01, SW-V02, SW-V05. A multi-hour stall under repeated gate transitions remains unreproduced in test. |
| SW-V46 | **Open, design item:** a completed meeting whose stored transcript covers materially less of its duration than its recorded audio raises no notice at any layer. The 2026-10-09 per-device activity and transcription throughput fields are a rolling live window and are not retained, so they cannot establish whether a past meeting was transcribed in full, and `/health` describes current health only. Proposed: on meeting close, compare meeting duration against per-device chunk coverage and transcript span, and persist one bounded notice carrying a fixed reason code and numeric coverage fractions per numeric device scope — no transcript text, title, attendee, device name or path, consistent with the existing notice rules. This is observability only: such a notice reports a shortfall and must not claim which stage lost the audio, nor that the period was silent. Would have surfaced SW-V44 and SW-V45 within a day instead of three. |
| SW-V47 | **Partly validated, privacy reduction accepted by the owner:** `accessibilityWalkDisabled` (settings only, no UI control) stops every accessibility-hierarchy acquisition, so no inspected application builds a tree for ScreenWise. It reports `uia_walk_disabled` after the native window-policy checks, so exclusions still decide first; because no window can then produce hierarchy evidence, every verified window falls back to in-memory content screening, which is heuristic. Narrow focused-element probes (including the password/sensitive-field check), OCR and every non-UIA recording path are unaffected, and the exclusion, URL, incognito, DRM, lock and monitor/focus/identity gates still fail closed. Verified on the deployed `release` build that `bulk_acquisition_calls` and `hierarchy_structure_acquisitions` are 0, that only `uia_walk_disabled` is recorded, and that frames are still stored with `text_source=ocr` while the remaining placeholders came from `active_window_excluded`. Covered by unit tests (the engine fail-open matrix including a walk-disabled case, and the accessibility reason-code tests), RootFmt/DesktopFmt, the frontend export, a release-local build and a full `release` build. The screenpipe-db and screenpipe-core test counts previously credited here belonged to the separate dedicated-endpoints and path-safety work and exercised nothing in this mode; they are recorded under SW-V48. **Not validated:** no live measurement of any application's responsiveness with the mode on or off, so no performance claim is made. Two items listed here when this row was written have since been addressed and moved to SW-V48: the banner wording (the build deployed on 2026-10-19 carried pre-correction wording implying no accessibility data is read at all; the correction reaches the user only with the next deployment) and the breaker slow-success gap (now fixed, and itself unmeasured). |
| SW-V48 | **Partly validated, static checks only:** the 2026-10-20 security batch — F1 (`/raw_sql` on a `SQLITE_OPEN_READONLY` pool, one statement per request), F2 (lexical local-path validation plus a configured `SCREENWISE_BACKUP_DIR` backup root), F4 (bounded viewer read), F7 (`SO_EXCLUSIVEADDRUSE` on the API listener), the UIA breaker slow-success fix, ten dedicated endpoints replacing every in-app `/raw_sql` call, and dropping sqlx's `tls-rustls`. Verified by test and review only: screenpipe-a11y 292, screenpipe-db all green including 12 new query tests, screenpipe-core 105 including 13 path validators, screenpipe-engine all 12 targets, the desktop crate 204, frontend typecheck, 680 vitest, 150 bun and 2 loopback tests; RootFmt/DesktopFmt; regenerated Tauri bindings; an independent whole-diff review whose findings were fixed before the build. Both lockfiles dropped `rustls` 0.21.12, `rustls-pemfile` 1.0.4, `rustls-webpki` 0.101.7, `sct` 0.7.1 and `webpki-roots` 0.24.0, removing six advisories; `rustls` 0.23.40 remains via `reqwest` and is a separate item. **Not validated:** nothing in this batch has been exercised on a running installation. No live request was made to any new endpoint, so their responses are unverified against real data. The UNC/WebDAV/device rejection is validated only against path *forms* — no network test was made, and the validators are deliberately lexical, so a mapped network drive or a junction pointing at a share still routes over SMB (owner-configured, not caller-reachable). F7's exclusive bind was not exercised: in particular the stop-then-immediately-restart path, where a previous run's TIME_WAIT sockets can now refuse the bind, is covered only by a bounded 15 s retry that has never run on Windows. The breaker's 400 ms cost budget is a judgement, not a measurement: it is timed in our own process, so it may not fire at all for the application that motivated it, and when it does fire it withholds that window's frames for at least 30 s — an unmeasured reduction in capture coverage. See `docs/UIA_TIMING_TRIAL.md` for what the next trial must measure. |

Pi provisioning follow-up (2026-10-05, SW-V43): the pinned MIT Pi 0.75.4 package
installed explicitly (123 dependencies; two postinstalls left blocked), and the
owner-selected Apache-2.0 `ministral-3:latest` model was downloaded through the
existing Ollama 0.34.0 service. Its recorded digest is
`1922accd5827ebe6829e536369195db25eaf664528dc66206d646ea3bb386b71`.
Bundled Bun reported Pi 0.75.4. The managed child now overrides startup acquisition,
update and telemetry opt-ins; desktop compile and the focused command-environment
regression passed, with zero external dependency rebuilds. After owner-confirmed
provider rules were independently verified on Oct 6, a fresh tool-free Pi RPC
run passed two short arithmetic replies, ordered synthetic assistant persistence,
EOF exit zero and exact verified System32 console-host exit. Scoped Bun's fixed
TCP probe failed while the unscoped control connected; enforced native rules and
loopback listener inspection supplemented final zero non-loopback TCP/UDP counts.
Earlier zero-child and model-format failures remain evidence; six Python and 17
firewall-validator cases now pass. The console host is a verified OS helper outside
the application firewall scope, not proof of its packet isolation. A bounded
tool-free GUI mode is prepared: three focused Rust tests, launcher/staging
regressions, DesktopCheck and the release-local build passed with zero external
dependency rebuilds. The previous unrelated DesktopFmt failures remain.
GUI-managed conversation, other-RPC advisory
and normal/crash cleanup remain untested. No capture or GUI launched, no rules
removed and no commit/push occurred. Provisioning and headless RPC do not establish
GUI containment or useful activity retrieval.

## Automated interactive repair validation, 2026-10-01

The exact rebuilt release executable identified in `BUILD_NOTES.md` passed a
fresh 71-check normal-user preflight with the existing exact-path outbound block
rules. Preparation first exposed stale staged controller sources: the preflight
could validate a configured helper hash without verifying the helper file that
the launchers would execute. Preflight now resolves that helper, checks its
SHA-256 before creating an evidence directory, and records the successful pin
check. Source staging tests cover this ordering. After source-only restaging and
local fixture rebuilding, 48 manifest checks, 15 staging tests (one expected
symlink-privilege skip), 112 controller tests and 14 plan tests passed.

A fresh selected-output run wrote six audio chunks and eight transcription rows.
Each of the two fixed local speech markers appeared once in persisted search
results. Missing, wrong and valid bearer credentials produced 403/403/200,
`/health` returned 200, SQLite `quick_check` returned `ok`, and shutdown completed
on the first attempt. Fixed-pattern log inspection found no audio-shutdown
degradation, consumer-drain timeout, delivery-loss/possible-loss, persistence
degradation, acquisition-failure placeholder or frame-link TTL warning. This run
did not force a durable transcription backlog at shutdown and is not a complete
speech-accuracy or final-tail test.

A separate silent native privacy run completed its allowed, password,
excluded-foreground, excluded-background and final allowed phases. Allowed frame
deltas were two before and one after the protected phases; protected phases had
zero allowed-marker deltas, and every forbidden synthetic-marker delta remained
zero. The store held 14 frames and five UI events and passed SQLite
`quick_check`; authentication again produced 403/403/200 and shutdown was clean.
Log inspection found zero acquisition-failure placeholders, unexplained
frame-link TTL warnings, persistence degradation or panic files. One logical
password-state-unavailable warning appeared on two log surfaces. Because the run
was silent and input-free, it did not exercise the keyboard/clipboard
actual-suppression counter, image-pixel redaction, real DRM or arbitrary providers.

A subsequent native input run initially failed safely because the synthetic
fixture's managed `SendInput` structure did not match the 64-bit Windows ABI. No
forbidden marker persisted, cleanup passed, and the controller reported the run
as incomplete. The fixture now includes the native union's larger `MOUSEINPUT`
member and self-tests the expected 40-byte x64 layout. In the corrected fresh run,
one fixed ordinary keyboard marker persisted in `ui_events`, both fixed password
typing and password clipboard marker deltas were zero, and the safe password-
suppression counter increased by 23. Missing, wrong and valid bearer credentials
again returned 403/403/200, SQLite `quick_check` returned `ok`, and recorder stop,
clipboard restoration, fixture closure and exact-process cleanup all passed.

The final-tail controller then forced graceful stop while a selected-output
partial buffer was still below its normal 62-second emission threshold. The
pre-stop checkpoint contained zero chunks. Shutdown produced exactly one
13.87-second chunk, and both fixed markers joined that chunk. A distinct process
reopened the same fresh store, authenticated with the same 403/403/200 matrix,
found both original markers, persisted a separate restart control in chunk 2 and
shut down cleanly. Neither phase used force, reported unresolved workers or
shutdown issues, recovered a device, or crossed a privacy transition. Fixed-
pattern inspection found zero queued-work-discard, unconfirmed-worker, incomplete-
shutdown, persistence-degradation, possible-loss or panic markers. An independent
exact-path check found no tested process or listener after completion; only closed
loopback connections in `TIME_WAIT` remained temporarily under PID 0.

After the earlier audio and native-privacy controllers exited, an independent
normal-account exact-path inventory found no tested recorder, FFmpeg, FFprobe or
fixture process, no TCP or UDP endpoint owned by those paths, and no listener on
either configured test port. Captured screen, audio and transcript bodies were
not inspected; only fixed synthetic-marker counts and content-free diagnostics
were used.

## Outstanding test plan

| ID | Required scope |
|---|---|
| SW-T01 | Extend the passed audio-disabled lock transition to audio cancellation/recovery and stale-generation suppression; retain independent OS observations. |
| SW-T02 | **Scoped complete:** the exact Chrome rule and 74-check preflight passed; fixed allowed browser controls persisted while the browser-password and excluded-host markers remained at zero. Exact-path Chrome inventory and cleanup passed. This does not establish universal browser secrecy or actual firewall packet drops. |
| SW-T03 | **Scoped synthetic run complete:** after an initial pre-recording asset-pin refusal, the rebuilt fixtures were reviewed, repinned and passed the 71-check preflight. The fresh gated rerun observed 28 protected-phase samples, persisted one before and one after speech control, and kept the protected audio marker and all forbidden capture markers at zero through the final recheck. Authentication, SQLite integrity, first-attempt shutdown, fixture cleanup and independent process/endpoint checks passed. This is synthetic fixture evidence; sustained real protected playback remains separate and no DRM bypass is permitted. |
| SW-T04 | App-only and App::Title exclusions, rapid transitions, enumeration failure and race stress. |
| SW-T05 | **Scoped complete:** fixed ordinary clipboard text persisted, the password-phase secret marker remained at zero, recorder stop preceded opaque clipboard restoration, and cleanup passed. Live provider-failure, unknown-focus and non-text-format faults remain untested beyond deterministic checks. |
| SW-T06 | **Scoped complete:** three pinned local speech WAVs and the preferred 60-second collector passed 77 offline tests and a 16-asset pin closure. The fresh gated live run stopped before normal emission, retained its baseline and final-tail markers together in one 13.87-second partial chunk, found both after a distinct process restart, persisted a new restart control and completed both shutdowns cleanly without loss/degradation markers. Active-meeting shutdown, diarization quality and same-process restart remain separate checks. |
| SW-T07 | The long locked run covered combined WGC/UI/input/audio/STT counters, lock recovery and loss diagnostics. OCR output, unplug/replug, monitor changes, active overload and content accuracy still require controlled coverage. |
| SW-T08 | Fixed no-payload `screenpipe.exe` IPv4 TCP attempt passed blocked-versus-unscoped control. Usable external IPv6 and UDP controls plus OS drop tracing remain open. |
| SW-T09 | Desktop/WebView/MCP/optional executable scope: inventory relevant child processes before extending firewall claims. |
| SW-T10 | Owner-confirmed disposition/restoration of exact test rules, independent read-only final inspection and original milestone closeout. |
| SW-T11 | Visual desktop status and broader safe-notice audit across acquisition/audio/input failures and independent queues. |
| SW-T14 | **Scoped fixed-geometry live check complete:** after 140 relevant offline tests and a fresh 71-check normal-user preflight, three synthetic snapshot rows exercised the authenticated on-demand frame route. The clear positive control was byte-identical; 100% of the fixed PII ROI changed and retained 2.78% contrast; ordinary/sentinel changes were 0%/0.04%. A separately verified missing-OCR row produced a source-free placeholder changing 99.20% of the frame. Bearer checks, SQLite integrity, shutdown, listener closure and independent process/endpoint checks passed. Three focus/app/status UI rows were counted but their contents were not inspected. OCR recognition, real-screen privacy, async RF-DETR and general PII accuracy remain open. |
| SW-T12 | Extend the passing deterministic privacy-generation tests with live transition timing and the SW-V20 speaker-identity path. Inspect durable state as well as returned results; do not generalize the fixed persistence paths to universal stale-generation suppression. |
| SW-T13 | **Scoped complete:** diagnostic evidence showed every ordinary denial in the failing full-app run was stale. A narrower real-hook/real-UIA test separated provider-call duration from completed-probe gaps and reproduced tree work delaying the shared STA beyond the 75 ms permit. Password polling now has a dedicated STA and 25 ms target interval; the permit lifetime and fail-closed checks are unchanged. Two automatic ordinary/password cycles delivered 2/2 ordinary markers, 0 password markers and 14 suppressions per password phase, with zero ordinary denials and a 46.8 ms maximum probe gap. The corrected full-app controller then persisted one ordinary UI-event control, zero fixed password markers and 23 suppression notices, with authentication, SQLite integrity, clipboard restoration and clean shutdown passing. Arbitrary controls/providers and all race timings remain outside this scoped result. |

## Reuse and conduct

Use [the configurable test sources](scripts/windows/interactive-validation/README.md)
and [Windows setup](docs/WINDOWS_SETUP.md). Prepare in the background; request fresh
readiness with recording stopped and no full-screen takeover. No captured private
contents may be read without current authorization. Use explicit model/tool setup,
keep auth enabled, preserve loopback, and never change global firewall settings.
The three original local firewall rules remain installed pending owner disposition;
this public summary deliberately does not provide machine-specific removal commands.
A newly configured harness must pass its offline checks and a new authorized live
run; historical passes do not validate its portability changes.

## Scoped browser and clipboard validation, 2026-09-18

The first gated attempt ended incomplete before any phase with
`process_inventory_unavailable`. Chrome had exited between a Toolhelp snapshot
and its identity query, and child processes briefly outlived the root process.
Cleanup still stopped the recorder and fixture, restored the clipboard, closed
the loopback server and reached later exact-path process quiescence. The harness
was repaired to retry only that bounded exit race while retaining fail-closed
behavior for persistent unknown identities, and to allow exact-path Chrome
children a bounded drain after root shutdown. The complete controller suite then
passed 105 tests and the live preflight passed all 74 checks.

The fresh retry completed all five verified phases. Fixed public browser markers
had positive deltas of one each, the ordinary clipboard marker had a positive
delta of three, and the allowed clipboard control had a positive delta of one.
The browser-password, excluded-host and password-clipboard secret markers all
remained at zero in the final aggregate query. The store contained 12 frames and
eight UI events (two app switches, three clipboard events, one privacy notice and
two window-focus events); `PRAGMA quick_check` returned `ok`. Missing, wrong and
valid bearer requests returned 403/403/200 for each protected endpoint, `/health`
returned 200, and the recorder reported no persistence degradation.

Cleanup passed for the recorder, clipboard, exact-path browser process tree,
loopback fixture server, focus release, native fixture and final process
quiescence. A separate post-run inventory found zero scoped processes. Network
inspection found no listening or established TCP connections and no UDP endpoint
for the scoped paths; 45 TCP entries were only `TIME_WAIT`. The exact Chrome
outbound block rule was active with the reviewed non-loopback IPv4/IPv6 scope.
The batch made no deliberate browser-originated outbound attempt and collected no
packet-drop evidence (`outbound_attempt_samples` was zero), so this result must
not be described as proof that Chrome was offline. Only aggregate counts for
fixed synthetic markers were inspected; captured contents were not read.

## Status and deletion integration release validation, 2026-10-08

Twenty-four frontend tests, type checking/static export, three synthetic database
byte/store tests, five context-ordering fixture checks, both formatting presets
and DesktopCheck passed. Source review corrections cover delivery/shutdown alerts,
request-scoped cleanup results, unknown outcomes and cache invalidation.

Settled production builds passed with existing caches and reviewed baseline
adoption for the pinned Tauri feature change. Root: 6m31s, 785 external reused/
zero rebuilt, 12 workspace reused/seven rebuilt. Desktop: 11m01s, 1,065 external
reused/15 expected new variants, ten workspace reused/eight rebuilt, zero unexpected
rebuilds. Low memory headroom required staggered heavy builds despite opt-in
concurrency. The actual Tauri generated context and all 494 asset outputs predate
the application's dependency reference; next-run cache freshness is not claimed.

| Artifact | SHA256 |
|---|---|
| Recorder release | 7F6F38C2F3292A8B0F9C691A8C360C54DD7F01D47476AA856DC5D61CC05DEB2E |
| Desktop release | 5855BE901559CC9DD727603B2B3A2E2C7AE391DB5D894BA789D7388142616B9F |

The rebuilt recorder passed inert CLI checks. No desktop launch, live capture,
production-store read/migration, deployment, restart or firewall change occurred.
Runtime microphone signal, monitor transitions and installed-package preflight
remain unvalidated. Complete permanent Discard and pending-review access control
remain outside these scoped repairs. See the three milestone documents and the
updated data control discussion. No production performance or PS5.1 claim is made.

## Trustworthy live status release validation (2026-10-08)

The owner authorized usable recording status through release builds and commits.
The panel now separates gate observations, actual sample/capture completion and
successful storage, with current-session evidence and monotonic producer ages.
Missing/stale checks, response latency, visibility changes and clock anomalies
cannot promote old observations into current recording claims. See
[status coverage](docs/RECORDING_STATUS_UI.md#evidence-coverage-and-limits).

Validation used existing locked/offline caches and the canonical launcher:

- RootFmt passed; no Rust manifest, dependency or lockfile changes.
- `RootTest -Package screenpipe-config -Lib -TestFilter capture_` passed eight
  tests; 52 external artifacts reused, zero rebuilt; one workspace rebuilt.
- `RootTest -Package screenpipe-engine -Lib -TestFilter privacy_notices::tests`
  passed 11 tests; 685 external reused, zero rebuilt; nine workspace reused,
  seven rebuilt. `-TestFilter live_evidence_` then passed the typed-input test
  with all 685 external and 16 workspace artifacts reused.
- The config/engine test targets needed one-time reviewed `-AllowColdCache`
  adoption because their prior launcher signatures predated the earlier desktop
  manifest/lock change. All external dependencies were reused. No acquisition,
  reset or cache relocation occurred.
- TypeScript no-emit and 39 frontend regressions passed (26 parser, 13 dialog).
  Direct `node node_modules/next/dist/bin/next build` with telemetry disabled
  passed static export/type checking, retaining the existing unpdf warning and
  avoiding acquisition/staging prebuild scripts.
- `RootBuild -BuildProfile release -Jobs 2` passed in 6m04s; 785 external reused,
  zero rebuilt; 11 workspace reused, eight rebuilt. Inert version/help/record-help
  checks passed. Recorder SHA256:
  `61F9B38C181D56C2BEC5D3890615BD733BF9C5A069D45C4C3CCC4FA6B27929EC`.
- `DesktopBuild -BuildProfile release -Jobs 2` passed in 11m13s; 1,080 external
  reused, zero rebuilt; ten workspace reused, eight rebuilt. Desktop SHA256:
  `5EEE938B099BB9DAB75AD5C334196362279929687F369D4A6F25F9226D77F3B7`.
  Both release caches had matching baselines; no cold-cache flag was needed.
  Heavy builds were sequential to preserve memory headroom.

Independent read-only source review corrected stale producer gating, conservative
request-latency accounting, evidence-capacity/truncation handling and latest-report
wording, with no remaining actionable blocker reported. This is source/synthetic
and compilation evidence, not live GUI/hardware validation. No captured contents,
live data stores/APIs, recording, deployment, restart or firewall change occurred.
Secondary HD/reconciliation/import/live-provider paths remain incompletely
instrumented; OCR/interface capture evidence is conservative at paired persistence.
Retention/pending-review implementation remains separate.

## Audio activity release validation (2026-10-09)

The owner-authorized increment reports rolling observations separately for
microphone audio and computer audio output, with numeric device scope. Silent
and non-silent samples, raw VAD speech and uncertainty, accepted transcript
words/results stored, pre-VAD deferred audio and active inference tasks remain
distinct. Null/unavailable stages do not become zero activity. Bounded 100 ms
buckets preserve fractional callback duration until aggregate conversion, and
recent detector failures withhold VAD estimates until the failure ages out.

Stage windows count observation/completion time, not aligned captured audio.
Words are whitespace throughput counts, not accuracy. Active-task estimates
include already processed segments; neither their duration nor task age is an
exact remaining backlog. The sparse-output hint reports observations without
diagnosing a fault or classifying a one-sided conversation. See
[coverage](docs/RECORDING_STATUS_UI.md#audio-activity-and-transcription-throughput).

RootFmt, six config tests, one classifier test and 15 synthetic recorder pipeline
tests passed. Config reused 52 external artifacts; audio reused 552, with zero
external rebuilds. Reviewed standalone-audio cache adoption was needed because
its old baseline signature predated earlier build changes; the second audio
selection reused all artifacts. No dependency/lockfile change or acquisition.
Frontend 59 focused checks passed; 33 affected checks plus TypeScript passed
after final wording changes, and production Next export passed with only the
existing unpdf warning. Independent source review reported no remaining blocker
after measurement and wording corrections.

Canonical `RootBuild -BuildProfile release -Jobs 2` passed in 6m01s, with 785
external reused/zero rebuilt and 11 workspace reused/eight rebuilt. Inert
version/help/record-help passed without starting capture. Recorder SHA256:
`5166523ABA076862CCB8E54EABA638B0625EC79F2F93F5837AA7C638CF6163A3`.

Canonical `DesktopBuild -BuildProfile release -Jobs 2` passed in 11m30s, with
1,080 external reused/zero rebuilt and ten workspace reused/eight rebuilt.
Desktop SHA256:
`C16B067938A550D5941B7924A49250E6EBEEB7396C948503D001CE34D8E6582D`.
Both release caches had matching baselines. Builds were sequential for memory
headroom; no redundant release-local or warm-up build was run.

No capture, live data/API read, deployment/restart, desktop launch, hardware/GUI
trial or firewall change occurred. This is compilation and synthetic evidence,
not live transcription-quality validation. Secondary audio paths and complete
queue/segment tracing remain incompletely instrumented. Retention/pending-review
implementation and freshly authorized live validation remain separate milestones.

## Capture status, event-flap and maximised-window repair (2026-10-09)

The authorised increment repairs stale observer attribution, missing rule/policy
explanations, background UIA falsely reporting the feature disabled, and noisy
sample/input diagnostics. Three new UI checks distinguish deliberate maximised
window scoping from exclusions and from confirmed capture. Focused frontend
coverage is 106 unique checks; affected parser/dashboard/dialog selection has
73 checks. TypeScript and the final 16-page Next export passed with the existing
unpdf warning. No dependency acquisition or lockfile change.

Config 59, screen 131, accessibility 191 (23 live ignored), engine capture 45,
notice/API persistence 13, audio 16 serial and maintenance five regressions
passed. Audio's first parallel run exposed existing shared-global test
interference; serial execution passed without source repair. Exact selected
window propagation, background maximised-window metadata, invalid identity,
small overlays and full-monitor topmost precedence have deterministic coverage.
RootFmt passed. Final release-local RootBuild passed in 4m33s with all 785
external artifacts reused; DesktopBuild passed in 7m53s with all 1,080 reused.
No external dependencies were rebuilt. Versions and exact hashes are in the
[hand-off](docs/CAPTURE_FIX_HANDOFF.md).

The owner separately authorised bounded diagnostic-history pruning: 18,500 flood
rows removed, 1,024 original target transitions and all 2,078 other notices
preserved. Four authenticated API pages confirmed 3,102 survivors. No recorded
content was queried, no fake replacement rows or vacuum were used. Private
archive/receipt and transaction verification preserve the scoped evidence;
this is not a lossless reconstruction or full database restoration archive.

Later authorisation extended the same strict cleanup to three additional bounded
ranges ending 2026-10-09T05:15:00Z. Removed another 14,549 rows; retained 1,506
target transitions and 2,884 other notices unchanged. Total removal is 33,049.
Older non-flood history, unknown shapes, uncertain privacy/focus pairs, the small
output-audio dataset and later events remain untouched. See the hand-off table.

Synthetic window-overlay integration compilation and two pixel evaluator checks
passed, with its live test ignored by default. Fixture/controller checks and
metadata desktop preflight passed outside the restricted executor. Four freshly
consented attempts stopped before acquisition: first cause unrecorded; second
lost foreground after accepted activation; third passed owner-click readiness
but failed independent-overlay ownership because WinForms assigned an implicit
owner; a fourth child exited without retained details. The owner-authorised
gpt-6-astra agent replaced the fixture with two independent simple forms, no
click/focus/owner manipulation/parent-handle coupling. Self-test/Python syntax,
RootFmt, ten pins and two offline image evaluator tests passed; narrow rebuild
7.33s/433 external reused/zero rebuilt. The fresh-consented replacement then
passed in 3.53s (native test 0.88s): target/overlay/underlying colour controls 1.0,
overlay colour in target 0.0, separate PID/native-max/bounds/Z checks passed.
Both owned processes closed; images were discarded in memory. This is empirical
proof for the synthetic opaque overlay on the production WGC primitive, not an
in-flight state-mutation or UIA test. No production deployment,
restart, recording session, firewall change or live soak is performed here.
See [master checklist](docs/CAPTURE_FIX_MASTER_CHECKLIST.md),
[event repair and historical limits](docs/CAPTURE_EVENT_FLAP_FIX.md) and
[authorised window-scoping plan](docs/VISIBLE_WINDOW_CAPTURE_PLAN.md).

The later stored-target extension passed three pre-acquisition mutations with
fresh consent in 9.10s on the owner desktop. Every cyan baseline was 1.0.
After an ordinary non-topmost foreground cover, raw WGC returned last-painted
green target pixels (1.0), with replacement magenta 0.0. Minimised/closed targets
returned capture errors. Real production `verify_windows_capture_target`
rejected each changed target; no replacement/monitor acquisition, saved image
or recorder persistence was exercised. This does not prove an in-flight race
or continuous frame freshness. The preceding sandbox-account attempt failed
all baseline captures with `0x80070424`; no mutations occurred. Metadata-only
preflight and a fresh-consented unchanged retry passed in the verified owner
context. Test-only compilation took 57.84s, all 433 external artifacts reused;
two offline tests passed and two live tests were ignored by default. RootFmt
passed. Production candidate binaries and source were unchanged.

The owner then confirmed deployment. Metadata-only verification found the
running desktop hash matched the candidate and process start was
2026-10-09T06:09:27.871258Z. The final authorised one-off cleanup used that
conservative cutoff, removing 3,268 further flood rows and preserving 426 target
transitions plus all 651 other notices unchanged. Five bounded ranges total
36,317 removed/8,569 retained. Private archive/receipt verification preceded
exact-row deletion; no post-cutoff events were included. The separate client
owns API behaviour verification; no production soak or agent restart was run.
