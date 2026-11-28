//! Content-free interval observations. No capture permit is needed to enqueue.
//! Producers must use numeric local scopes; device labels and paths are forbidden.
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex, OnceLock,
};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureChannel {
    Screen,
    ScreenStorage,
    Ocr,
    Accessibility,
    Keyboard,
    Clipboard,
    Pointer,
    Microphone,
    OutputAudio,
    Transcription,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSource {
    PrivacyAdmission,
    ContentProtection,
    MonitorCapture,
    CaptureOperation,
    WindowPolicy,
    InputPrivacy,
    AudioDevice,
    AudioProcessing,
    Power,
    UserPreference,
    Permission,
    Persistence,
    Redaction,
    Session,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureScope {
    Global,
    Monitor(u32),
    Device(u64),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureCondition {
    Admitted,
    Suppressed,
    Failed,
    Redacted,
    PartiallyRedacted,
    ActiveWindowOnly,
    Deferred,
    Silent,
    NoCallbacks,
    Stopped,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureReason {
    GateOpen,
    ScreenLocked,
    SchedulePaused,
    ProtectedContentMatched,
    ForegroundUnavailable,
    ForegroundNotEnumerated,
    InputNativeFocusUnavailable,
    InputFocusedElementFailed,
    InputFocusOwnershipFailed,
    InputPasswordPropertyFailed,
    InputPasswordPropertyUnsupported,
    InputFocusVerificationFailed,
    InputVisualPrivacyClosed,
    InputWorkerInitializationFailed,
    ForegroundChanged,
    BrowserUrlUnverified,
    ContentProtectionGate,
    PowerCapturePaused,
    PowerScreenshotsDisabled,
    PowerTranscriptionDeferred,
    UserPaused,
    UserStopped,
    Disabled,
    DeviceUnavailable,
    DeviceStartFailed,
    DeviceStreamFailed,
    DeviceRecovery,
    CaptureCheckFailed,
    AccessDenied,
    ExcludedForeground,
    ExcludedBackground,
    MaximisedWindowOnly,
    OutsideIncludeFilter,
    NoSafeWindow,
    InconsistentFocus,
    WindowMetadataUnavailable,
    MonitorAcquisitionFailed,
    ActiveWindowAcquisitionFailed,
    PostCaptureCheckFailed,
    AccessibilityIncomplete,
    UiaWalkTimeout,
    UiaNodeLimit,
    UiaDepthLimit,
    UiaPropertyTextLimit,
    UiaAggregateTextLimit,
    UiaProviderFailure,
    UiaBackoff,
    UiaInitializationFailed,
    UiaWalkDisabled,
    AccessibilityPrivacyUnverified,
    AccessibilityProcessingContinues,
    PasswordField,
    InputCheckUnavailable,
    InputCheckStale,
    InputFocusChanged,
    InputGenerationChanged,
    InputWorkerContended,
    ActiveInputDeferral,
    MonitorInactive,
    MonitorDisconnected,
    CaptureFailure,
    TranscriptionDeferred,
    PrivacyGenerationInvalidated,
    SilentInput,
    SessionStopped,
    PrivateBrowsing,
    PiiTextRedaction,
    NoAudioCallbacks,
    DiagnosticsTruncated,
    RecorderUi,
    BuiltinApplication,
    ShellSurface,
    MonitorUnverified,
    PermissionNeeded,
    PermissionLost,
    /// In-memory content screening matched a fixed rule; the frame was withheld.
    ContentScreeningBlocked,
    /// Required in-memory content screening could not complete; the frame was withheld.
    ContentScreeningUnavailable,
    /// UIA privacy evidence was unavailable for a window configured to fail
    /// open; the frame is admitted only after in-memory content screening.
    AccessibilityFailOpenScreened,
    /// In-memory content screening found only redactable secrets; they were
    /// blacked out / replaced in memory before the frame was written.
    ContentScreeningRedacted,
}
impl CaptureReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::GateOpen => "capture_gate_open",
            Self::ScreenLocked => "capture_screen_locked",
            Self::SchedulePaused => "capture_schedule_paused",
            Self::ProtectedContentMatched => "capture_protected_content_matched",
            Self::ForegroundUnavailable => "capture_foreground_unavailable",
            Self::ForegroundNotEnumerated => "capture_foreground_not_enumerated",
            Self::InputNativeFocusUnavailable => "capture_input_native_focus_unavailable",
            Self::InputFocusedElementFailed => "capture_input_focused_element_failed",
            Self::InputFocusOwnershipFailed => "capture_input_focus_ownership_failed",
            Self::InputPasswordPropertyFailed => "capture_input_password_property_failed",
            Self::InputPasswordPropertyUnsupported => "capture_input_password_property_unsupported",
            Self::InputFocusVerificationFailed => "capture_input_focus_verification_failed",
            Self::InputVisualPrivacyClosed => "capture_input_visual_privacy_closed",
            Self::InputWorkerInitializationFailed => "capture_input_worker_initialization_failed",
            Self::ForegroundChanged => "capture_foreground_changed",
            Self::BrowserUrlUnverified => "capture_browser_url_unverified",
            Self::ContentProtectionGate => "capture_content_protection_gate",
            Self::PowerCapturePaused => "capture_power_paused",
            Self::PowerScreenshotsDisabled => "capture_power_screenshots_disabled",
            Self::PowerTranscriptionDeferred => "transcription_power_deferred",
            Self::UserPaused => "capture_user_paused",
            Self::UserStopped => "capture_user_stopped",
            Self::Disabled => "capture_disabled",
            Self::DeviceUnavailable => "capture_device_unavailable",
            Self::DeviceStartFailed => "capture_device_start_failed",
            Self::DeviceStreamFailed => "capture_device_stream_failed",
            Self::DeviceRecovery => "capture_device_recovery",
            Self::CaptureCheckFailed => "capture_check_failed",
            Self::AccessDenied => "capture_access_denied",
            Self::ExcludedForeground => "capture_excluded_foreground",
            Self::ExcludedBackground => "capture_excluded_background",
            Self::MaximisedWindowOnly => "capture_maximised_window_only",
            Self::OutsideIncludeFilter => "capture_outside_include_filter",
            Self::NoSafeWindow => "capture_no_safe_window",
            Self::InconsistentFocus => "capture_inconsistent_focus",
            Self::WindowMetadataUnavailable => "capture_window_metadata_unavailable",
            Self::MonitorAcquisitionFailed => "capture_monitor_acquisition_failed",
            Self::ActiveWindowAcquisitionFailed => "capture_active_window_acquisition_failed",
            Self::PostCaptureCheckFailed => "capture_post_check_failed",
            Self::AccessibilityIncomplete => "capture_accessibility_incomplete",
            Self::UiaWalkTimeout => "capture_uia_walk_timeout",
            Self::UiaNodeLimit => "capture_uia_node_limit",
            Self::UiaDepthLimit => "capture_uia_depth_limit",
            Self::UiaPropertyTextLimit => "capture_uia_property_text_limit",
            Self::UiaAggregateTextLimit => "capture_uia_aggregate_text_limit",
            Self::UiaProviderFailure => "capture_uia_provider_failure",
            Self::UiaBackoff => "capture_uia_backoff",
            Self::UiaInitializationFailed => "capture_uia_initialization_failed",
            Self::UiaWalkDisabled => "capture_uia_walk_disabled",
            Self::AccessibilityPrivacyUnverified => "capture_accessibility_privacy_unverified",
            Self::AccessibilityProcessingContinues => "capture_accessibility_processing_continues",
            Self::PasswordField => "capture_password_field",
            Self::InputCheckUnavailable => "capture_input_check_unavailable",
            Self::InputCheckStale => "capture_input_check_stale",
            Self::InputFocusChanged => "capture_input_focus_changed",
            Self::InputGenerationChanged => "capture_input_generation_changed",
            Self::InputWorkerContended => "capture_input_worker_contended",
            Self::ActiveInputDeferral => "capture_active_input_deferral",
            Self::MonitorInactive => "capture_monitor_inactive",
            Self::MonitorDisconnected => "capture_monitor_disconnected",
            Self::CaptureFailure => "capture_failed",
            Self::TranscriptionDeferred => "transcription_deferred",
            Self::PrivacyGenerationInvalidated => "capture_privacy_generation_invalidated",
            Self::SilentInput => "capture_silent_input",
            Self::SessionStopped => "capture_session_stopped",
            Self::PrivateBrowsing => "capture_private_browsing",
            Self::PiiTextRedaction => "capture_pii_text_redaction",
            Self::NoAudioCallbacks => "capture_no_audio_callbacks",
            Self::DiagnosticsTruncated => "capture_diagnostics_truncated",
            Self::RecorderUi => "capture_recorder_ui_excluded",
            Self::BuiltinApplication => "capture_builtin_application_excluded",
            Self::ShellSurface => "capture_shell_surface_unavailable",
            Self::MonitorUnverified => "capture_monitor_unverified",
            Self::PermissionNeeded => "capture_permission_required",
            Self::PermissionLost => "capture_permission_lost",
            Self::ContentScreeningBlocked => "capture_content_screening_blocked",
            Self::ContentScreeningUnavailable => "capture_content_screening_unavailable",
            Self::AccessibilityFailOpenScreened => "capture_accessibility_fail_open_screened",
            Self::ContentScreeningRedacted => "capture_content_screening_redacted",
        }
    }
}
/// Fixed, content-free causes carried from UIA traversal to persisted frame decisions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessibilityStopReason {
    Timeout,
    Nodes,
    Depth,
    PropertyText,
    AggregateText,
    Provider,
    Backoff,
    Initialization,
    /// Tree walking is switched off by configuration. No provider call was made,
    /// so the target application paid nothing for this attempt.
    WalkDisabled,
}
impl AccessibilityStopReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::Timeout => "uia_walk_timeout",
            Self::Nodes => "uia_node_limit",
            Self::Depth => "uia_depth_limit",
            Self::PropertyText => "uia_property_text_limit",
            Self::AggregateText => "uia_aggregate_text_limit",
            Self::Provider => "uia_provider_failure",
            Self::Backoff => "uia_backoff",
            Self::Initialization => "uia_initialization_failed",
            Self::WalkDisabled => "uia_walk_disabled",
        }
    }
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "uia_walk_timeout" => Self::Timeout,
            "uia_node_limit" => Self::Nodes,
            "uia_depth_limit" => Self::Depth,
            "uia_property_text_limit" => Self::PropertyText,
            "uia_aggregate_text_limit" => Self::AggregateText,
            "uia_provider_failure" => Self::Provider,
            "uia_backoff" => Self::Backoff,
            "uia_initialization_failed" => Self::Initialization,
            "uia_walk_disabled" => Self::WalkDisabled,
            _ => return None,
        })
    }
    pub fn capture_reason(self) -> CaptureReason {
        match self {
            Self::Timeout => CaptureReason::UiaWalkTimeout,
            Self::Nodes => CaptureReason::UiaNodeLimit,
            Self::Depth => CaptureReason::UiaDepthLimit,
            Self::PropertyText => CaptureReason::UiaPropertyTextLimit,
            Self::AggregateText => CaptureReason::UiaAggregateTextLimit,
            Self::Provider => CaptureReason::UiaProviderFailure,
            Self::Backoff => CaptureReason::UiaBackoff,
            Self::Initialization => CaptureReason::UiaInitializationFailed,
            Self::WalkDisabled => CaptureReason::UiaWalkDisabled,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleOrigin {
    IgnoredWindows,
    IncludedWindows,
    IgnoredUrls,
    Builtin,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    AppOrTitleSubstring,
    AppAndTitleSubstring,
    AppSubstring,
    UrlDomain,
    UrlTitleHeuristic,
    BuiltinApp,
    IncludeAdmission,
    UiaSubtreeExclusion,
    UiaDocumentUrl,
    NativeWindowPolicy,
    DrmUrl,
}
/// Index refers to the unchanged source configuration list, including empty entries.
/// Resolve sensitive matching text locally; never copy it into an event or log.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleReference {
    pub origin: RuleOrigin,
    pub index: u32,
    pub kind: RuleKind,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureDiagnostic {
    pub channel: CaptureChannel,
    pub source: DiagnosticSource,
    pub scope: CaptureScope,
    pub condition: CaptureCondition,
    pub reasons: Vec<CaptureReason>,
    pub rules: Vec<RuleReference>,
    pub excluded_apps: Vec<String>,
    pub observed_at_ms: u64,
    pub since_ms: u64,
    pub previous_since_ms: Option<u64>,
}
impl CaptureDiagnostic {
    pub fn message(&self) -> String {
        let channel = match self.channel {
            CaptureChannel::Screen => "Screen",
            CaptureChannel::ScreenStorage => "Screenshot storage",
            CaptureChannel::Ocr => "OCR",
            CaptureChannel::Accessibility => "UI/accessibility",
            CaptureChannel::Keyboard => "Keyboard content",
            CaptureChannel::Clipboard => "Clipboard content",
            CaptureChannel::Pointer => "Pointer events",
            CaptureChannel::Microphone => "Microphone",
            CaptureChannel::OutputAudio => "System/output audio",
            CaptureChannel::Transcription => "Transcription",
        };
        let scope = match self.scope {
            CaptureScope::Global => String::new(),
            CaptureScope::Monitor(id) => format!(" monitor {id}"),
            CaptureScope::Device(id) => format!(" device {id}"),
        };
        let condition = match self.condition {
            CaptureCondition::Admitted => "admission open",
            CaptureCondition::Suppressed => "suppressed",
            CaptureCondition::Failed => "failed",
            CaptureCondition::Redacted => "replaced by a redaction frame",
            CaptureCondition::PartiallyRedacted => "partially redacted",
            CaptureCondition::ActiveWindowOnly => "active window only",
            CaptureCondition::Deferred => "processing deferred",
            CaptureCondition::Silent => "silent samples received",
            CaptureCondition::NoCallbacks => "no audio callbacks observed",
            CaptureCondition::Stopped => "stopped",
        };
        let reasons = self
            .reasons
            .iter()
            .map(|reason| {
                reason
                    .code()
                    .trim_start_matches("capture_")
                    .trim_start_matches("transcription_")
                    .replace('_', " ")
            })
            .collect::<Vec<_>>()
            .join(", ");
        let mut message = format!("{channel}{scope}: {condition} ({reasons}).");
        if self
            .reasons
            .contains(&CaptureReason::AccessibilityPrivacyUnverified)
        {
            message.push_str(" Accessibility retrieval failure blocks screenshot storage and OCR: required privacy checks are unresolved.");
        } else if self
            .reasons
            .contains(&CaptureReason::AccessibilityProcessingContinues)
        {
            message.push_str(" Screenshot storage and OCR proceed despite accessibility retrieval failure; applicable privacy checks passed independently.");
        } else if self
            .reasons
            .contains(&CaptureReason::AccessibilityFailOpenScreened)
        {
            message.push_str(" Accessibility privacy checks are unresolved for a window configured to fail open; frames are stored only after in-memory content screening passes.");
        }
        if self
            .reasons
            .contains(&CaptureReason::ContentScreeningUnavailable)
        {
            message.push_str(" Content screening could not complete, so the frame was withheld.");
        } else if self
            .reasons
            .contains(&CaptureReason::ContentScreeningBlocked)
        {
            message
                .push_str(" Content screening matched a blocking rule, so the frame was withheld.");
        } else if self
            .reasons
            .contains(&CaptureReason::ContentScreeningRedacted)
        {
            message.push_str(
                " Content screening found secrets that were redacted in memory before the frame was saved.",
            );
        }
        if !self.rules.is_empty() {
            // Exact rule indices already live in diagnostic.rules. Group the
            // fixed human description rather than duplicating each reference
            // in every screen/OCR notice and input-search privacy row.
            let mut groups: Vec<(RuleOrigin, RuleKind, usize)> = Vec::new();
            for rule in &self.rules {
                if let Some(group) = groups
                    .iter_mut()
                    .find(|group| group.0 == rule.origin && group.1 == rule.kind)
                {
                    group.2 += 1;
                } else {
                    groups.push((rule.origin, rule.kind, 1));
                }
            }
            message.push_str(&format!(
                " Rules: {}.",
                groups
                    .iter()
                    .map(|(origin, kind, count)| {
                        let check = match kind {
                            RuleKind::UiaSubtreeExclusion => "nested window/document exclusion",
                            RuleKind::UiaDocumentUrl => "accessibility document URL exclusion",
                            RuleKind::NativeWindowPolicy => {
                                "current window identity/title privacy verification"
                            }
                            RuleKind::DrmUrl => "protected-content document URL policy",
                            _ => return format!("{origin:?}: {count} {kind:?}"),
                        };
                        format!("{origin:?}: {count} {check} unresolved")
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if self.condition == CaptureCondition::Admitted {
            message.push_str(" Other gates and availability still apply.");
        }
        message
    }
    pub fn is_safe(&self) -> bool {
        self.reasons.len() <= 32
            && self.rules.len() <= 32
            && self.excluded_apps.len() <= 32
            && self.excluded_apps.iter().all(|app| {
                app.len() <= 120
                    && app.ends_with(".exe")
                    && app
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b" ._-".contains(&c))
            })
    }
}
type Key = (CaptureChannel, DiagnosticSource, CaptureScope);
// Diagnostic history only: capture permits, live observations, samples and
// watchdogs remain immediate. One second spans many audio buffers/UIA polls;
// for per-frame window policy it absorbs a state seen in a single frame.
const NOISY_DIAGNOSTIC_DWELL_MS: u64 = 1_000;
// A partial-redaction interval stays open while redacted frames recur and
// closes once none was seen for this long after the first clean or routine
// cropped frame. Two default idle-capture periods (30 s), so one clean idle
// frame between redacted ones does not close it. Routine window churn in
// between does not restart the wait, and the close keeps that first frame as
// its onset.
const REDACTION_CLOSE_DWELL_MS: u64 = 60_000;

/// How long a changed state must hold before history publishes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Dwell {
    /// The same state must be observed throughout; any other observation
    /// (including the published state) restarts the wait.
    Steady(u64),
    /// Transient input suppression from the published open gate, held as a
    /// [`SuppressionSpan`] until the live record has held it this long.
    Recurring(u64),
    /// Partial-redaction close or narrowing, held in its own slot: Steady,
    /// except that clean and routine cropped frames count as one close
    /// ([`hold_close`]).
    Closing(u64),
}

/// A held Steady or Closing change.
struct Candidate {
    first: CaptureDiagnostic,
    started: u64,
}

/// A held transient input suppression (`Dwell::Recurring`) as the live record
/// holds it. Each observation's state lasts until the next observation on the
/// key, also across an observation gap (a stalled probe). An admitted gap
/// between rejections belongs to the span while it is shorter than the dwell.
struct SuppressionSpan {
    /// The first rejection's `since_ms`: the span's live onset.
    onset_since_ms: u64,
    onset_tick: u64,
    /// The latest rejection observed in the span.
    latest: CaptureDiagnostic,
    /// The first admitted observation after `latest`, while admission holds.
    admitted_since: Option<u64>,
    dwell: u64,
}

impl SuppressionSpan {
    fn open(event: &CaptureDiagnostic, dwell: u64, tick_ms: u64) -> Self {
        Self {
            onset_since_ms: event.since_ms,
            onset_tick: tick_ms,
            latest: event.clone(),
            admitted_since: None,
            dwell,
        }
    }

    /// The span persisted, still suppressed, across any observation gap up to
    /// `tick_ms` and has lasted the dwell: the live record held it that long.
    fn qualifies(&self, tick_ms: u64) -> bool {
        self.admitted_since.is_none() && tick_ms.saturating_sub(self.onset_tick) >= self.dwell
    }

    /// Admission has held for the dwell since the latest rejection, so the
    /// span ended without qualifying.
    fn lapsed(&self, tick_ms: u64) -> bool {
        self.admitted_since
            .is_some_and(|since| tick_ms.saturating_sub(since) >= self.dwell)
    }

    /// The published row carries the latest rejection's reasons (the state
    /// the live record held last), the span's onset as `since_ms` and the
    /// confirming observation's time as `observed_at_ms`.
    fn row(self, confirming: &CaptureDiagnostic) -> CaptureDiagnostic {
        let mut row = self.latest;
        row.since_ms = self.onset_since_ms;
        row.observed_at_ms = confirming.observed_at_ms;
        row
    }
}

#[derive(Default)]
struct DiagnosticTransition {
    published: Option<CaptureDiagnostic>,
    candidate: Option<Candidate>,
    /// The partial-redaction close/narrowing, held apart from `candidate` so
    /// a routine window excursion neither restarts nor hides behind it.
    closing: Option<Candidate>,
    /// Exists only while the published state is the input open gate.
    span: Option<SuppressionSpan>,
    /// Tick of the latest observation on this key, to recognise a stall.
    last_tick: Option<u64>,
}

/// `excluded_apps` is attribution kept in the live state; a changed app list
/// alone is not a new privacy state and does not start a history interval.
fn same_state(a: &CaptureDiagnostic, b: &CaptureDiagnostic) -> bool {
    a.condition == b.condition && a.reasons == b.reasons && a.rules == b.rules
}

fn noisy_key(event: &CaptureDiagnostic) -> bool {
    matches!(
        (event.channel, event.source),
        (
            CaptureChannel::Microphone | CaptureChannel::OutputAudio,
            DiagnosticSource::AudioProcessing
        ) | (
            CaptureChannel::Keyboard | CaptureChannel::Clipboard,
            DiagnosticSource::InputPrivacy
        ) | (
            _,
            DiagnosticSource::WindowPolicy | DiagnosticSource::Redaction
        )
    )
}

/// Input-probe failures caused by polling or focus churn. Password fields,
/// password-property failures, the closed visual gate, excluded foregrounds
/// and worker initialisation are real pauses or failures, never listed here.
fn transient_input_reason(reason: CaptureReason) -> bool {
    matches!(
        reason,
        CaptureReason::InputCheckUnavailable
            | CaptureReason::InputCheckStale
            | CaptureReason::InputGenerationChanged
            | CaptureReason::InputFocusChanged
            | CaptureReason::InputWorkerContended
            | CaptureReason::InputNativeFocusUnavailable
            | CaptureReason::InputFocusOwnershipFailed
            | CaptureReason::InputFocusVerificationFailed
            | CaptureReason::InputFocusedElementFailed
    )
}

/// Window-policy states that follow ordinary window switching: the open gate,
/// background-only cropping (including background windows outside an include
/// filter) and fail-closed foreground/focus churn. Excluded, private or
/// not-included foregrounds, DRM/content screening, UIA and capture failures
/// are absent, so they (and any mix with them) publish at once.
fn routine_window_state(event: &CaptureDiagnostic) -> bool {
    if event.source != DiagnosticSource::WindowPolicy || event.reasons.is_empty() {
        return false;
    }
    match event.condition {
        CaptureCondition::Admitted => event.reasons == [CaptureReason::GateOpen],
        CaptureCondition::ActiveWindowOnly => event.reasons.iter().all(|reason| {
            matches!(
                reason,
                CaptureReason::ExcludedBackground
                    | CaptureReason::MaximisedWindowOnly
                    | CaptureReason::OutsideIncludeFilter
            )
        }),
        CaptureCondition::Redacted | CaptureCondition::Suppressed => {
            event.reasons.iter().all(|reason| {
                matches!(
                    reason,
                    CaptureReason::ForegroundChanged
                        | CaptureReason::ForegroundUnavailable
                        | CaptureReason::ForegroundNotEnumerated
                        | CaptureReason::InconsistentFocus
                        | CaptureReason::WindowMetadataUnavailable
                        | CaptureReason::ShellSurface
                        | CaptureReason::MonitorInactive
                )
            })
        }
        _ => false,
    }
}

/// A stored frame that ends a partial-redaction interval after the closing
/// dwell: the open gate, or a routine background-only crop. The open-gate arm
/// is source-agnostic (the Redaction source closes to it as well);
/// `routine_window_state` is WindowPolicy-only, so it cannot replace that arm.
fn redaction_close_state(event: &CaptureDiagnostic) -> bool {
    (event.condition == CaptureCondition::Admitted && event.reasons == [CaptureReason::GateOpen])
        || (event.condition == CaptureCondition::ActiveWindowOnly && routine_window_state(event))
}

/// The publish decision for a change from `previous`. `None` publishes now:
/// initial states, stops, failures and real privacy pauses are never held.
fn transition_dwell(previous: &CaptureDiagnostic, event: &CaptureDiagnostic) -> Option<Dwell> {
    const STEADY: Dwell = Dwell::Steady(NOISY_DIAGNOSTIC_DWELL_MS);
    match (event.source, event.condition) {
        (DiagnosticSource::AudioProcessing, CaptureCondition::Silent) => {
            return (event.reasons == [CaptureReason::SilentInput]).then_some(STEADY);
        }
        (DiagnosticSource::AudioProcessing, CaptureCondition::Admitted) => {
            return (event.reasons == [CaptureReason::GateOpen]
                && previous.condition == CaptureCondition::Silent)
                .then_some(STEADY);
        }
        (DiagnosticSource::InputPrivacy, CaptureCondition::Admitted) => {
            return (event.reasons == [CaptureReason::GateOpen]
                && previous.condition == CaptureCondition::Suppressed)
                .then_some(STEADY);
        }
        // Rejections of transient cause only (focus churn, stale polls) from
        // the open gate are held as a `SuppressionSpan`; a cause change inside
        // a published suppression needs a steady second. Any other reason is
        // immediate.
        (DiagnosticSource::InputPrivacy, CaptureCondition::Suppressed) => {
            if event.reasons.is_empty()
                || !event.reasons.iter().copied().all(transient_input_reason)
            {
                return None;
            }
            return match previous.condition {
                CaptureCondition::Admitted => Some(Dwell::Recurring(NOISY_DIAGNOSTIC_DWELL_MS)),
                CaptureCondition::Suppressed
                    if previous.reasons.iter().copied().all(transient_input_reason) =>
                {
                    Some(STEADY)
                }
                _ => None,
            };
        }
        _ => {}
    }
    // Reopening after a stop is reported like an initial state.
    if previous.condition == CaptureCondition::Stopped {
        return None;
    }
    // One partial-redaction interval while redacted frames recur: it closes to
    // the open gate, or drops reasons, only after the closing dwell. An added
    // reason (a failure, fail-open screening, another redaction) is a new
    // finding and publishes at once; routine pauses keep their 1 s dwell. A
    // routine background-only crop is a stored frame like the open gate, so it
    // closes the interval only after the closing dwell too (owner, 2026-11-28).
    if previous.condition == CaptureCondition::PartiallyRedacted {
        let close = redaction_close_state(event);
        let narrowed = event.condition == CaptureCondition::PartiallyRedacted
            && event.rules == previous.rules
            && event
                .reasons
                .iter()
                .all(|reason| previous.reasons.contains(reason));
        if close || narrowed {
            return Some(Dwell::Closing(REDACTION_CLOSE_DWELL_MS));
        }
    }
    routine_window_state(event).then_some(STEADY)
}

impl DiagnosticTransition {
    /// Rows to publish, in order: a held suppression that the live record
    /// already held for the dwell, then this observation's own change.
    fn observe(&mut self, event: CaptureDiagnostic, tick_ms: u64) -> Vec<CaptureDiagnostic> {
        let gap = self
            .last_tick
            .replace(tick_ms)
            .map(|last| tick_ms.saturating_sub(last));
        let mut rows = Vec::new();
        let decision = self
            .published
            .as_ref()
            .filter(|previous| !same_state(previous, &event))
            .and_then(|previous| transition_dwell(previous, &event));
        if let Some(Dwell::Recurring(dwell)) = decision {
            if let Some(row) = self.reject(event, dwell, gap, tick_ms) {
                rows.push(self.publish(row));
            }
            return rows;
        }
        // Nothing replaces or discards a held suppression before it is
        // published if it qualifies. Only the open gate keeps it held, as an
        // admitted gap, until admission has lasted the dwell.
        if let Some(mut span) = self.span.take() {
            if span.qualifies(tick_ms) {
                rows.push(self.publish(span.row(&event)));
            } else if self
                .published
                .as_ref()
                .is_some_and(|previous| same_state(previous, &event))
                && !span.lapsed(tick_ms)
            {
                span.admitted_since.get_or_insert(tick_ms);
                self.span = Some(span);
            }
        }
        rows.extend(self.advance(event, tick_ms));
        rows
    }

    /// A transient input rejection from the published open gate. Returns the
    /// row to publish once the span qualifies.
    fn reject(
        &mut self,
        event: CaptureDiagnostic,
        dwell: u64,
        gap: Option<u64>,
        tick_ms: u64,
    ) -> Option<CaptureDiagnostic> {
        let span = match self.span.take().filter(|span| !span.lapsed(tick_ms)) {
            Some(mut span) => {
                span.latest = event.clone();
                span.admitted_since = None;
                span
            }
            // The first poll after no observation for the dwell (a stalled
            // probe) reports the rejections of that whole gap, so it is
            // published at once with its own live onset, never earlier.
            None if gap.is_some_and(|gap| gap >= dwell) => return Some(event),
            None => SuppressionSpan::open(&event, dwell, tick_ms),
        };
        if span.qualifies(tick_ms) {
            return Some(span.row(&event));
        }
        self.span = Some(span);
        None
    }

    /// Immediate changes and the Steady and Closing dwells.
    fn advance(&mut self, mut event: CaptureDiagnostic, tick_ms: u64) -> Option<CaptureDiagnostic> {
        if self
            .published
            .as_ref()
            .is_some_and(|previous| same_state(previous, &event))
        {
            // The published state recurring ends a held change; a recurring
            // redacted frame restarts the redaction close.
            self.candidate = None;
            self.closing = None;
            return None;
        }
        let held = match self
            .published
            .as_ref()
            .and_then(|previous| transition_dwell(previous, &event))
        {
            None => false,
            Some(Dwell::Closing(required)) => {
                // A closing or narrowed frame ends any routine excursion.
                self.candidate = None;
                hold_close(&mut self.closing, &mut event, required, tick_ms)
            }
            // `observe` routes Recurring to the span before this point.
            Some(Dwell::Steady(required) | Dwell::Recurring(required)) => {
                hold(&mut self.candidate, &mut event, required, tick_ms)
            }
        };
        if held {
            return None;
        }
        Some(self.publish(event))
    }

    fn publish(&mut self, mut event: CaptureDiagnostic) -> CaptureDiagnostic {
        event.previous_since_ms = self.published.as_ref().map(|previous| previous.since_ms);
        self.candidate = None;
        self.closing = None;
        self.span = None;
        self.published = Some(event.clone());
        event
    }
}

/// Advances one held Steady or Closing change; true while it is still held.
/// On confirmation `event` carries the held change's first onset.
fn hold(
    slot: &mut Option<Candidate>,
    event: &mut CaptureDiagnostic,
    required: u64,
    tick_ms: u64,
) -> bool {
    match slot {
        Some(candidate) if tick_ms >= candidate.started && same_state(&candidate.first, event) => {
            if tick_ms - candidate.started < required {
                return true;
            }
            event.since_ms = candidate.first.since_ms;
            false
        }
        _ => {
            *slot = Some(Candidate {
                first: event.clone(),
                started: tick_ms,
            });
            true
        }
    }
}

/// Advances the held partial-redaction close or narrowing; true while it is
/// still held. Clean and routine cropped frames are one close: switching
/// between them neither restarts the wait nor moves its first onset. A crop
/// seen during the wait is what the close reports (the latest one seen), so
/// history never shows the open gate for a period that included cropping; a
/// clean run after it publishes after its own dwell.
fn hold_close(
    slot: &mut Option<Candidate>,
    event: &mut CaptureDiagnostic,
    required: u64,
    tick_ms: u64,
) -> bool {
    // Fold the family into one held state, then let `hold` decide.
    if let Some(candidate) = slot.as_mut().filter(|candidate| {
        tick_ms >= candidate.started
            && redaction_close_state(&candidate.first)
            && redaction_close_state(event)
    }) {
        if event.condition == CaptureCondition::ActiveWindowOnly {
            let since_ms = candidate.first.since_ms;
            candidate.first = event.clone();
            candidate.first.since_ms = since_ms;
        } else if !same_state(&candidate.first, event) {
            let observed_at_ms = event.observed_at_ms;
            *event = candidate.first.clone();
            event.observed_at_ms = observed_at_ms;
        }
    }
    hold(slot, event, required, tick_ms)
}

fn diagnostic_tick_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[derive(Default)]
struct Diagnostics {
    current: HashMap<Key, CaptureDiagnostic>,
    transitions: HashMap<Key, DiagnosticTransition>,
    pending: VecDeque<CaptureDiagnostic>,
    dropped_observations: u64,
    reported_pressure: bool,
    reported_drops: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticDeliveryCondition {
    NearCapacity,
    Recovered,
    ConfirmedLoss,
}
#[derive(Clone, Copy, Debug)]
pub struct DiagnosticDeliveryNotice {
    pub condition: DiagnosticDeliveryCondition,
    pub status: DiagnosticDeliveryStatus,
}
type DeliveryReporter = fn(DiagnosticDeliveryNotice);
static DELIVERY_REPORTER: OnceLock<DeliveryReporter> = OnceLock::new();
/// Install before startup observations. This fixed numeric reporter is separate
/// from the diagnostic queue/SQLite and is always invoked outside its mutex.
pub fn set_delivery_reporter(reporter: DeliveryReporter) {
    if DELIVERY_REPORTER.set(reporter).is_err() {
        return;
    }
    let notices = store()
        .lock()
        .map(|store| store.initial_delivery_notices())
        .unwrap_or_default();
    report_delivery_notices(notices);
}
fn report_delivery_notices(notices: Vec<DiagnosticDeliveryNotice>) {
    if let Some(reporter) = DELIVERY_REPORTER.get() {
        for notice in notices {
            reporter(notice);
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct DiagnosticDeliveryStatus {
    pub near_capacity: bool,
    pub pending_observations: usize,
    pub tracked_intervals: usize,
    pub dropped_observations: u64,
}
pub fn delivery_status() -> DiagnosticDeliveryStatus {
    let state = store().lock().unwrap_or_else(|error| error.into_inner());
    state.delivery_status()
}
static STORE: OnceLock<Mutex<Diagnostics>> = OnceLock::new();
static DEGRADED: AtomicBool = AtomicBool::new(false);
fn store() -> &'static Mutex<Diagnostics> {
    STORE.get_or_init(|| Mutex::new(Diagnostics::default()))
}
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
impl Diagnostics {
    fn initial_delivery_notices(&self) -> Vec<DiagnosticDeliveryNotice> {
        let status = self.delivery_status();
        let mut notices = Vec::new();
        if status.near_capacity {
            notices.push(DiagnosticDeliveryNotice {
                condition: DiagnosticDeliveryCondition::NearCapacity,
                status,
            });
        }
        if status.dropped_observations > 0 {
            notices.push(DiagnosticDeliveryNotice {
                condition: DiagnosticDeliveryCondition::ConfirmedLoss,
                status,
            });
        }
        notices
    }
    fn delivery_notices(&mut self) -> Vec<DiagnosticDeliveryNotice> {
        let status = self.delivery_status();
        let mut notices = Vec::new();
        if status.near_capacity != self.reported_pressure {
            self.reported_pressure = status.near_capacity;
            notices.push(DiagnosticDeliveryNotice {
                condition: if status.near_capacity {
                    DiagnosticDeliveryCondition::NearCapacity
                } else {
                    DiagnosticDeliveryCondition::Recovered
                },
                status,
            });
        }
        if status.dropped_observations != self.reported_drops {
            self.reported_drops = status.dropped_observations;
            notices.push(DiagnosticDeliveryNotice {
                condition: DiagnosticDeliveryCondition::ConfirmedLoss,
                status,
            });
        }
        notices
    }
    fn delivery_status(&self) -> DiagnosticDeliveryStatus {
        DiagnosticDeliveryStatus {
            near_capacity: self.pending.len() >= 3276 || self.current.len() >= 3276,
            pending_observations: self.pending.len(),
            tracked_intervals: self.current.len(),
            dropped_observations: self.dropped_observations,
        }
    }
    fn observe(&mut self, event: CaptureDiagnostic) -> Vec<DiagnosticDeliveryNotice> {
        self.observe_at(event, diagnostic_tick_ms())
    }
    // Explicit monotonic time makes buffer/probe regressions deterministic.
    fn observe_at(
        &mut self,
        mut event: CaptureDiagnostic,
        tick_ms: u64,
    ) -> Vec<DiagnosticDeliveryNotice> {
        if event.reasons.len() > 32 || event.rules.len() > 32 {
            DEGRADED.store(true, Ordering::Relaxed);
            event.reasons.truncate(32);
            event.rules.truncate(32);
        }
        event.reasons.sort_unstable();
        event.reasons.dedup();
        let key = (event.channel, event.source, event.scope);
        if let Some(previous) = self.current.get_mut(&key) {
            if same_state(previous, &event) {
                event.since_ms = previous.since_ms;
                event.previous_since_ms = previous.previous_since_ms;
                if !noisy_key(&event) {
                    previous.observed_at_ms = event.observed_at_ms;
                    return Vec::new();
                }
            } else {
                event.previous_since_ms = Some(previous.since_ms);
            }
        }
        if self.current.len() >= 4096 && !self.current.contains_key(&key) {
            self.dropped_observations = self.dropped_observations.saturating_add(1);
            DEGRADED.store(true, Ordering::Relaxed);
            return self.delivery_notices();
        }
        self.current.insert(key, event.clone());
        let rows = if noisy_key(&event) {
            self.transitions
                .entry(key)
                .or_default()
                .observe(event, tick_ms)
        } else {
            vec![event]
        };
        if rows.is_empty() {
            return Vec::new();
        }
        for row in rows {
            if self.pending.len() >= 4096 {
                self.dropped_observations = self.dropped_observations.saturating_add(1);
                DEGRADED.store(true, Ordering::Relaxed);
            } else {
                self.pending.push_back(row);
            }
        }
        self.delivery_notices()
    }
}
pub fn observe(
    channel: CaptureChannel,
    source: DiagnosticSource,
    scope: CaptureScope,
    condition: CaptureCondition,
    reasons: Vec<CaptureReason>,
    rules: Vec<RuleReference>,
) {
    if crate::live_capture_status::monitor_disconnected(scope)
        && reasons != [CaptureReason::MonitorDisconnected]
    {
        return;
    }
    crate::live_capture_status::checked(channel, source, scope);
    let now = now_ms();
    let notices = match store().lock() {
        Ok(mut store) => store.observe(CaptureDiagnostic {
            channel,
            source,
            scope,
            condition,
            reasons,
            rules,
            excluded_apps: Vec::new(),
            observed_at_ms: now,
            since_ms: now,
            previous_since_ms: None,
        }),
        Err(_) => {
            DEGRADED.store(true, Ordering::Relaxed);
            Vec::new()
        }
    };
    report_delivery_notices(notices);
}
/// Call only with executable basenames verified by the window-policy sampler.
/// This activity metadata is returned through authenticated local APIs, not logs.
pub fn observe_window(
    channel: CaptureChannel,
    scope: CaptureScope,
    condition: CaptureCondition,
    reasons: Vec<CaptureReason>,
    rules: Vec<RuleReference>,
    mut excluded_apps: Vec<String>,
) {
    if crate::live_capture_status::monitor_disconnected(scope) {
        return;
    }
    crate::live_capture_status::checked(channel, DiagnosticSource::WindowPolicy, scope);
    excluded_apps.retain(|app| {
        app.len() <= 120
            && app.ends_with(".exe")
            && app
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b" ._-".contains(&c))
    });
    excluded_apps.sort();
    excluded_apps.dedup();
    excluded_apps.truncate(32);
    let now = now_ms();
    let notices = match store().lock() {
        Ok(mut store) => store.observe(CaptureDiagnostic {
            channel,
            source: DiagnosticSource::WindowPolicy,
            scope,
            condition,
            reasons,
            rules,
            excluded_apps,
            observed_at_ms: now,
            since_ms: now,
            previous_since_ms: None,
        }),
        Err(_) => {
            DEGRADED.store(true, Ordering::Relaxed);
            Vec::new()
        }
    };
    report_delivery_notices(notices);
}
pub fn drain() -> Vec<CaptureDiagnostic> {
    let (pending, notices) = match store().lock() {
        Ok(mut store) => {
            let pending = store.pending.drain(..).collect();
            (pending, store.delivery_notices())
        }
        Err(_) => {
            DEGRADED.store(true, Ordering::Relaxed);
            (Vec::new(), Vec::new())
        }
    };
    report_delivery_notices(notices);
    pending
}
pub fn current() -> Vec<CaptureDiagnostic> {
    match store().lock() {
        Ok(store) => store.current.values().cloned().collect(),
        Err(_) => {
            DEGRADED.store(true, Ordering::Relaxed);
            Vec::new()
        }
    }
}
/// Retire current producer states without deleting their queued/persisted history.
pub(crate) fn disconnect_monitor(id: u32) {
    for event in current()
        .into_iter()
        .filter(|event| event.scope == CaptureScope::Monitor(id))
    {
        observe(
            event.channel,
            event.source,
            event.scope,
            CaptureCondition::Stopped,
            vec![CaptureReason::MonitorDisconnected],
            Vec::new(),
        );
    }
}
pub(crate) fn reset_monitor(id: u32) {
    if let Ok(mut state) = store().lock() {
        state
            .current
            .retain(|(_, _, scope), _| *scope != CaptureScope::Monitor(id));
        state
            .transitions
            .retain(|(_, _, scope), _| *scope != CaptureScope::Monitor(id));
    }
}
pub fn degraded() -> bool {
    DEGRADED.load(Ordering::Relaxed)
}
pub fn finish_session() {
    for event in current() {
        observe(
            event.channel,
            event.source,
            event.scope,
            CaptureCondition::Stopped,
            vec![CaptureReason::SessionStopped],
            Vec::new(),
        );
    }
}
pub fn close_source(scope: CaptureScope, source: DiagnosticSource, reason: CaptureReason) {
    for event in current().into_iter().filter(|event| {
        event.scope == scope
            && event.source == source
            && event.condition != CaptureCondition::Stopped
    }) {
        observe(
            event.channel,
            source,
            scope,
            CaptureCondition::Stopped,
            vec![reason],
            Vec::new(),
        );
    }
}

/// Persisted `frames.capture_privacy.outcome` codes of the Windows capture
/// decision, shared by the capture path that writes them and the readers of
/// stored frames (the re-screen).
pub mod capture_outcome {
    pub const FULL_MONITOR: &str = "full_monitor";
    pub const ACTIVE_WINDOW_ONLY: &str = "active_window_only";
    pub const REDACTED: &str = "redacted";
    pub const CAPTURE_FAILED: &str = "capture_failed";

    /// A withheld capture whose stored image is a fixed notice.
    pub fn is_placeholder(outcome: &str) -> bool {
        outcome == REDACTED || outcome == CAPTURE_FAILED
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    static DELIVERY_NOTICES: Mutex<Vec<DiagnosticDeliveryNotice>> = Mutex::new(Vec::new());

    #[test]
    fn repeated_uia_rule_messages_are_compact_and_keep_exact_structured_references() {
        let mut event = fixture(CaptureChannel::Screen, 100);
        event.reasons = vec![
            CaptureReason::UiaWalkTimeout,
            CaptureReason::AccessibilityPrivacyUnverified,
        ];
        event.rules = (0..22)
            .map(|index| RuleReference {
                origin: RuleOrigin::IgnoredWindows,
                index,
                kind: RuleKind::UiaSubtreeExclusion,
            })
            .collect();
        event.rules.push(RuleReference {
            origin: RuleOrigin::Builtin,
            index: 0,
            kind: RuleKind::DrmUrl,
        });
        let message = event.message();
        assert!(message.contains("IgnoredWindows: 22 nested window/document exclusion unresolved"));
        assert!(message.contains("Builtin: 1 protected-content document URL policy unresolved"));
        assert!(message.contains("blocks screenshot storage and OCR"));
        assert_eq!(
            message.matches("nested window/document exclusion").count(),
            1
        );
        assert!(message.len() < 500);
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["rules"].as_array().unwrap().len(), 23);
        assert_eq!(json["rules"][21]["index"], 21);
        assert_eq!(json["rules"][22]["kind"], "drm_url");
    }

    #[test]
    fn content_screening_reasons_use_fixed_codes_and_messages() {
        for (reason, serialized, label, suffix) in [
            (
                CaptureReason::ContentScreeningBlocked,
                "content_screening_blocked",
                "content screening blocked",
                "matched a blocking rule",
            ),
            (
                CaptureReason::ContentScreeningUnavailable,
                "content_screening_unavailable",
                "content screening unavailable",
                "could not complete",
            ),
            (
                CaptureReason::AccessibilityFailOpenScreened,
                "accessibility_fail_open_screened",
                "accessibility fail open screened",
                "configured to fail open",
            ),
            (
                CaptureReason::ContentScreeningRedacted,
                "content_screening_redacted",
                "content screening redacted",
                "redacted in memory before the frame was saved",
            ),
        ] {
            assert_eq!(reason.code(), format!("capture_{serialized}"));
            let mut event = fixture(CaptureChannel::Screen, 100);
            event.condition = CaptureCondition::Redacted;
            event.reasons = vec![reason];
            assert!(event.is_safe());
            let message = event.message();
            assert!(message.contains(label), "{message}");
            assert!(message.contains(suffix), "{message}");
            let json = serde_json::to_value(&event).unwrap();
            assert_eq!(json["reasons"][0], serialized);
            let restored: CaptureDiagnostic = serde_json::from_value(json).unwrap();
            assert_eq!(restored.reasons, [reason]);
        }
    }

    fn simulated_event(
        channel: CaptureChannel,
        source: DiagnosticSource,
        scope: CaptureScope,
        condition: CaptureCondition,
        reason: CaptureReason,
        at: u64,
    ) -> CaptureDiagnostic {
        CaptureDiagnostic {
            channel,
            source,
            scope,
            condition,
            reasons: vec![reason],
            rules: Vec::new(),
            excluded_apps: Vec::new(),
            observed_at_ms: at,
            since_ms: at,
            previous_since_ms: None,
        }
    }

    #[test]
    fn silent_buffers_with_brief_reopens_emit_only_sustained_transitions() {
        for channel in [CaptureChannel::Microphone, CaptureChannel::OutputAudio] {
            let mut diagnostics = Diagnostics::default();
            let sample = |silent, at| {
                simulated_event(
                    channel,
                    DiagnosticSource::AudioProcessing,
                    CaptureScope::Device(1),
                    if silent {
                        CaptureCondition::Silent
                    } else {
                        CaptureCondition::Admitted
                    },
                    if silent {
                        CaptureReason::SilentInput
                    } else {
                        CaptureReason::GateOpen
                    },
                    at,
                )
            };
            diagnostics.observe_at(sample(true, 0), 0);
            for at in (10..60_000).step_by(10) {
                // A 100ms non-silent burst every two seconds must not clear silence.
                diagnostics.observe_at(sample(at % 2_000 >= 100, at), at);
            }
            assert_eq!(diagnostics.pending.len(), 1);
            for at in (60_000..=61_000).step_by(10) {
                diagnostics.observe_at(sample(false, at), at);
            }
            assert_eq!(diagnostics.pending.len(), 2);
            let recovery = diagnostics.pending.back().unwrap();
            assert_eq!(recovery.condition, CaptureCondition::Admitted);
            assert_eq!(recovery.since_ms, 60_000);
            assert_eq!(recovery.observed_at_ms, 61_000);
            assert_eq!(recovery.previous_since_ms, Some(0));
            for at in (62_000..=63_000).step_by(10) {
                diagnostics.observe_at(sample(true, at), at);
            }
            assert_eq!(diagnostics.pending.len(), 3);
            assert_eq!(
                diagnostics.pending.back().unwrap().condition,
                CaptureCondition::Silent
            );
        }
    }

    #[test]
    fn input_check_flaps_keep_one_suppression_until_stable_recovery() {
        for channel in [CaptureChannel::Keyboard, CaptureChannel::Clipboard] {
            let mut diagnostics = Diagnostics::default();
            let input = |condition, reason, at| {
                simulated_event(
                    channel,
                    DiagnosticSource::InputPrivacy,
                    CaptureScope::Global,
                    condition,
                    reason,
                    at,
                )
            };
            diagnostics.observe_at(
                input(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
                0,
            );
            diagnostics.observe_at(
                input(
                    CaptureCondition::Suppressed,
                    CaptureReason::InputCheckUnavailable,
                    1,
                ),
                1,
            );
            for at in (10..30_000).step_by(10) {
                let (condition, reason) = match at % 40 {
                    0 => (CaptureCondition::Admitted, CaptureReason::GateOpen),
                    10 => (
                        CaptureCondition::Suppressed,
                        CaptureReason::InputCheckUnavailable,
                    ),
                    20 => (CaptureCondition::Suppressed, CaptureReason::InputCheckStale),
                    _ => (
                        CaptureCondition::Suppressed,
                        CaptureReason::InputGenerationChanged,
                    ),
                };
                diagnostics.observe_at(input(condition, reason, at), at);
            }
            assert_eq!(diagnostics.pending.len(), 2);
            // Live truth/heartbeats are immediate even while history holds recovery.
            diagnostics.observe_at(
                input(CaptureCondition::Admitted, CaptureReason::GateOpen, 30_000),
                30_000,
            );
            assert_eq!(
                diagnostics.current.values().next().unwrap().condition,
                CaptureCondition::Admitted
            );
            diagnostics.observe_at(
                input(CaptureCondition::Admitted, CaptureReason::GateOpen, 30_999),
                30_999,
            );
            assert_eq!(diagnostics.pending.len(), 2);
            diagnostics.observe_at(
                input(CaptureCondition::Admitted, CaptureReason::GateOpen, 31_000),
                31_000,
            );
            assert_eq!(diagnostics.pending.len(), 3);
        }
    }

    #[test]
    fn sustained_input_cause_change_is_reported_once_and_password_is_immediate() {
        let mut diagnostics = Diagnostics::default();
        let input = |reason, at| {
            simulated_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                CaptureCondition::Suppressed,
                reason,
                at,
            )
        };
        diagnostics.observe_at(input(CaptureReason::InputCheckUnavailable, 0), 0);
        for at in (10..=1_010).step_by(10) {
            diagnostics.observe_at(input(CaptureReason::InputCheckStale, at), at);
        }
        assert_eq!(diagnostics.pending.len(), 2);
        diagnostics.observe_at(input(CaptureReason::PasswordField, 1_011), 1_011);
        assert_eq!(diagnostics.pending.len(), 3);
        diagnostics.observe_at(
            input(CaptureReason::InputPasswordPropertyFailed, 1_012),
            1_012,
        );
        assert_eq!(diagnostics.pending.len(), 4);
    }

    #[test]
    fn real_failures_stops_no_callbacks_and_other_gates_bypass_dwell() {
        let mut diagnostics = Diagnostics::default();
        let audio = |condition, reason, at| {
            simulated_event(
                CaptureChannel::OutputAudio,
                DiagnosticSource::AudioProcessing,
                CaptureScope::Device(2),
                condition,
                reason,
                at,
            )
        };
        diagnostics.observe_at(
            audio(CaptureCondition::Silent, CaptureReason::SilentInput, 0),
            0,
        );
        diagnostics.observe_at(
            audio(CaptureCondition::Admitted, CaptureReason::GateOpen, 1),
            1,
        );
        diagnostics.observe_at(
            audio(
                CaptureCondition::NoCallbacks,
                CaptureReason::NoAudioCallbacks,
                2,
            ),
            2,
        );
        diagnostics.observe_at(
            audio(CaptureCondition::Stopped, CaptureReason::DeviceRecovery, 3),
            3,
        );
        diagnostics.observe_at(
            audio(CaptureCondition::Admitted, CaptureReason::GateOpen, 4),
            4,
        );
        diagnostics.observe_at(
            audio(CaptureCondition::Stopped, CaptureReason::SessionStopped, 5),
            5,
        );
        assert_eq!(diagnostics.pending.len(), 5);
        for condition in [
            CaptureCondition::Admitted,
            CaptureCondition::Failed,
            CaptureCondition::Redacted,
            CaptureCondition::Suppressed,
            CaptureCondition::Admitted,
        ] {
            diagnostics.observe_at(
                simulated_event(
                    CaptureChannel::Screen,
                    DiagnosticSource::MonitorCapture,
                    CaptureScope::Monitor(65701),
                    condition,
                    CaptureReason::CaptureFailure,
                    6,
                ),
                6,
            );
        }
        assert_eq!(diagnostics.pending.len(), 10);
        for condition in [CaptureCondition::Suppressed, CaptureCondition::Admitted] {
            diagnostics.observe_at(
                simulated_event(
                    CaptureChannel::Keyboard,
                    DiagnosticSource::PrivacyAdmission,
                    CaptureScope::Global,
                    condition,
                    CaptureReason::ScreenLocked,
                    7,
                ),
                7,
            );
        }
        assert_eq!(diagnostics.pending.len(), 12);
    }

    #[test]
    fn dwell_is_per_source_device_and_uses_monotonic_not_calendar_time() {
        let mut diagnostics = Diagnostics::default();
        let audio = |id, condition, reason, calendar| {
            simulated_event(
                CaptureChannel::Microphone,
                DiagnosticSource::AudioProcessing,
                CaptureScope::Device(id),
                condition,
                reason,
                calendar,
            )
        };
        diagnostics.observe_at(
            audio(
                1,
                CaptureCondition::Silent,
                CaptureReason::SilentInput,
                10_000,
            ),
            0,
        );
        diagnostics.observe_at(
            audio(
                2,
                CaptureCondition::Admitted,
                CaptureReason::GateOpen,
                10_000,
            ),
            0,
        );
        diagnostics.observe_at(
            audio(
                1,
                CaptureCondition::Admitted,
                CaptureReason::GateOpen,
                9_000,
            ),
            10,
        );
        diagnostics.observe_at(
            audio(
                2,
                CaptureCondition::Silent,
                CaptureReason::SilentInput,
                20_000,
            ),
            20,
        );
        diagnostics.observe_at(
            audio(
                1,
                CaptureCondition::Admitted,
                CaptureReason::GateOpen,
                1_000_000,
            ),
            1_010,
        );
        assert_eq!(diagnostics.pending.len(), 3);
        diagnostics.observe_at(
            audio(
                2,
                CaptureCondition::Silent,
                CaptureReason::SilentInput,
                20_001,
            ),
            1_020,
        );
        assert_eq!(diagnostics.pending.len(), 4);
    }

    fn multi_reason_event(
        channel: CaptureChannel,
        source: DiagnosticSource,
        scope: CaptureScope,
        condition: CaptureCondition,
        reasons: &[CaptureReason],
        at: u64,
    ) -> CaptureDiagnostic {
        let mut event = simulated_event(channel, source, scope, condition, reasons[0], at);
        event.reasons = reasons.to_vec();
        event
    }

    #[test]
    fn focus_churn_bursts_are_absorbed_and_sustained_focus_failure_publishes() {
        const FOCUS_REASONS: [CaptureReason; 4] = [
            CaptureReason::InputNativeFocusUnavailable,
            CaptureReason::InputFocusOwnershipFailed,
            CaptureReason::InputFocusVerificationFailed,
            CaptureReason::InputFocusedElementFailed,
        ];
        for reason in FOCUS_REASONS {
            for channel in [CaptureChannel::Keyboard, CaptureChannel::Clipboard] {
                let mut diagnostics = Diagnostics::default();
                let input = |condition, reason, at| {
                    simulated_event(
                        channel,
                        DiagnosticSource::InputPrivacy,
                        CaptureScope::Global,
                        condition,
                        reason,
                        at,
                    )
                };
                let open = |at| input(CaptureCondition::Admitted, CaptureReason::GateOpen, at);
                diagnostics.observe_at(open(0), 0);
                // A focus change: brief failed probes inside one second.
                for at in (100..900).step_by(50) {
                    let event = if at % 100 == 0 {
                        input(CaptureCondition::Suppressed, reason, at)
                    } else {
                        open(at)
                    };
                    diagnostics.observe_at(event, at);
                }
                for at in (900..5_000).step_by(50) {
                    diagnostics.observe_at(open(at), at);
                }
                assert_eq!(diagnostics.pending.len(), 1, "{reason:?} burst published");
                // A sustained failure publishes once, with its first onset.
                for at in (5_000..=6_000).step_by(10) {
                    diagnostics.observe_at(input(CaptureCondition::Suppressed, reason, at), at);
                }
                assert_eq!(diagnostics.pending.len(), 2, "{reason:?}");
                let published = diagnostics.pending.back().unwrap();
                assert_eq!(published.condition, CaptureCondition::Suppressed);
                assert_eq!(published.reasons, [reason]);
                assert_eq!(published.since_ms, 5_000);
                assert_eq!(published.previous_since_ms, Some(0));
                // Per-poll alternation among focus reasons is not a new state.
                for at in (6_010..8_000).step_by(10) {
                    let other = FOCUS_REASONS[(at / 10) as usize % FOCUS_REASONS.len()];
                    diagnostics.observe_at(input(CaptureCondition::Suppressed, other, at), at);
                }
                assert_eq!(diagnostics.pending.len(), 2, "{reason:?}");
            }
        }
        // Continual flapping is still reported once rather than hidden.
        let mut diagnostics = Diagnostics::default();
        let input = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                condition,
                reason,
                at,
            )
        };
        diagnostics.observe_at(
            input(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
            0,
        );
        for at in (100..=1_100).step_by(50) {
            let event = if at % 100 == 0 {
                input(
                    CaptureCondition::Suppressed,
                    CaptureReason::InputFocusOwnershipFailed,
                    at,
                )
            } else {
                input(CaptureCondition::Admitted, CaptureReason::GateOpen, at)
            };
            diagnostics.observe_at(event, at);
        }
        assert_eq!(diagnostics.pending.len(), 2);
        assert_eq!(diagnostics.pending.back().unwrap().since_ms, 100);
    }

    #[test]
    fn first_real_pause_is_immediate_from_admitted_state() {
        let keyboard = |reasons: &[CaptureReason], at| {
            multi_reason_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                CaptureCondition::Suppressed,
                reasons,
                at,
            )
        };
        for reasons in [
            &[CaptureReason::PasswordField][..],
            &[CaptureReason::ExcludedForeground],
            &[CaptureReason::InputVisualPrivacyClosed],
            &[CaptureReason::InputPasswordPropertyFailed],
            // A real pause mixed with focus churn is not churn.
            &[
                CaptureReason::InputFocusOwnershipFailed,
                CaptureReason::PasswordField,
            ],
        ] {
            let mut diagnostics = Diagnostics::default();
            let mut open = keyboard(&[CaptureReason::GateOpen], 0);
            open.condition = CaptureCondition::Admitted;
            diagnostics.observe_at(open, 0);
            diagnostics.observe_at(keyboard(reasons, 10), 10);
            assert_eq!(diagnostics.pending.len(), 2, "{reasons:?}");
        }
        for (channel, condition, reason) in [
            (
                CaptureChannel::Screen,
                CaptureCondition::Redacted,
                CaptureReason::ExcludedForeground,
            ),
            (
                CaptureChannel::Ocr,
                CaptureCondition::Redacted,
                CaptureReason::PrivateBrowsing,
            ),
            (
                CaptureChannel::Accessibility,
                CaptureCondition::Suppressed,
                CaptureReason::ExcludedForeground,
            ),
            (
                CaptureChannel::Screen,
                CaptureCondition::ActiveWindowOnly,
                CaptureReason::PrivateBrowsing,
            ),
            (
                CaptureChannel::Screen,
                CaptureCondition::Redacted,
                CaptureReason::ContentScreeningBlocked,
            ),
        ] {
            let mut diagnostics = Diagnostics::default();
            let window = |condition, reason, at| {
                simulated_event(
                    channel,
                    DiagnosticSource::WindowPolicy,
                    CaptureScope::Monitor(1),
                    condition,
                    reason,
                    at,
                )
            };
            diagnostics.observe_at(
                window(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
                0,
            );
            diagnostics.observe_at(window(condition, reason, 10), 10);
            assert_eq!(diagnostics.pending.len(), 2, "{reason:?}");
        }
    }

    #[test]
    fn window_policy_flips_inside_dwell_are_absorbed() {
        for channel in [
            CaptureChannel::Screen,
            CaptureChannel::Ocr,
            CaptureChannel::Accessibility,
        ] {
            let mut diagnostics = Diagnostics::default();
            let window = |condition, reason, at| {
                simulated_event(
                    channel,
                    DiagnosticSource::WindowPolicy,
                    CaptureScope::Monitor(1),
                    condition,
                    reason,
                    at,
                )
            };
            let open = |at| window(CaptureCondition::Admitted, CaptureReason::GateOpen, at);
            diagnostics.observe_at(open(0), 0);
            let churn = [
                (
                    CaptureCondition::ActiveWindowOnly,
                    CaptureReason::ExcludedBackground,
                ),
                (CaptureCondition::Redacted, CaptureReason::ForegroundChanged),
                (CaptureCondition::Redacted, CaptureReason::InconsistentFocus),
                (CaptureCondition::Suppressed, CaptureReason::MonitorInactive),
                (CaptureCondition::Redacted, CaptureReason::ShellSurface),
            ];
            // Each churn state lasts a single frame between admitted frames.
            for (index, at) in (200..10_000).step_by(200).enumerate() {
                let event = if index % 2 == 0 {
                    let (condition, reason) = churn[(index / 2) % churn.len()];
                    window(condition, reason, at)
                } else {
                    open(at)
                };
                diagnostics.observe_at(event, at);
            }
            assert_eq!(diagnostics.pending.len(), 1, "{channel:?}");
            // Brief excursions from a held pause do not end it either.
            let excluded = |at| {
                window(
                    CaptureCondition::Redacted,
                    CaptureReason::ExcludedForeground,
                    at,
                )
            };
            diagnostics.observe_at(excluded(10_000), 10_000);
            assert_eq!(diagnostics.pending.len(), 2);
            diagnostics.observe_at(open(10_200), 10_200);
            diagnostics.observe_at(excluded(10_400), 10_400);
            assert_eq!(diagnostics.pending.len(), 2);
            // A sustained routine state publishes once after the dwell.
            for at in (11_000..=12_000).step_by(200) {
                diagnostics.observe_at(open(at), at);
            }
            assert_eq!(diagnostics.pending.len(), 3, "{channel:?}");
            let published = diagnostics.pending.back().unwrap();
            assert_eq!(published.condition, CaptureCondition::Admitted);
            assert_eq!(published.since_ms, 11_000);
            assert_eq!(published.previous_since_ms, Some(10_000));
        }
    }

    #[test]
    fn alternating_redaction_keeps_one_interval_until_closing_dwell() {
        for (channel, source) in [
            (CaptureChannel::Accessibility, DiagnosticSource::Redaction),
            (CaptureChannel::Ocr, DiagnosticSource::Redaction),
            (CaptureChannel::Pointer, DiagnosticSource::Redaction),
            (CaptureChannel::Screen, DiagnosticSource::WindowPolicy),
        ] {
            let mut diagnostics = Diagnostics::default();
            let frame = |condition, reasons: &[CaptureReason], at| {
                multi_reason_event(
                    channel,
                    source,
                    CaptureScope::Monitor(1),
                    condition,
                    reasons,
                    at,
                )
            };
            let clean = |at| frame(CaptureCondition::Admitted, &[CaptureReason::GateOpen], at);
            diagnostics.observe_at(clean(0), 0);
            // Opening a redaction interval is immediate.
            diagnostics.observe_at(
                frame(
                    CaptureCondition::PartiallyRedacted,
                    &[CaptureReason::PiiTextRedaction],
                    5_000,
                ),
                5_000,
            );
            assert_eq!(diagnostics.pending.len(), 2);
            // Redacted frames keep recurring among clean ones. The added
            // redaction reason is published once; dropping it again is quiet.
            for (index, at) in (10_000..=120_000).step_by(5_000).enumerate() {
                let event = match index % 3 {
                    0 => clean(at),
                    1 => frame(
                        CaptureCondition::PartiallyRedacted,
                        &[
                            CaptureReason::ContentScreeningRedacted,
                            CaptureReason::PiiTextRedaction,
                        ],
                        at,
                    ),
                    _ => frame(
                        CaptureCondition::PartiallyRedacted,
                        &[CaptureReason::PiiTextRedaction],
                        at,
                    ),
                };
                diagnostics.observe_at(event, at);
            }
            assert_eq!(diagnostics.pending.len(), 3, "{channel:?}");
            let widened = diagnostics.pending.back().unwrap();
            assert_eq!(
                widened.reasons,
                [
                    CaptureReason::PiiTextRedaction,
                    CaptureReason::ContentScreeningRedacted
                ]
            );
            assert_eq!(widened.since_ms, 15_000);
            // Closes only after redaction was absent for the closing dwell.
            for at in (125_000..185_000).step_by(5_000) {
                diagnostics.observe_at(clean(at), at);
            }
            assert_eq!(diagnostics.pending.len(), 3, "{channel:?}");
            diagnostics.observe_at(clean(185_000), 185_000);
            assert_eq!(diagnostics.pending.len(), 4, "{channel:?}");
            let close = diagnostics.pending.back().unwrap();
            assert_eq!(close.condition, CaptureCondition::Admitted);
            assert_eq!(close.since_ms, 125_000);
            assert_eq!(close.previous_since_ms, Some(15_000));
        }
    }

    #[test]
    fn background_crop_after_partial_redaction_closes_after_closing_dwell() {
        for channel in [CaptureChannel::Screen, CaptureChannel::Ocr] {
            let mut diagnostics = Diagnostics::default();
            let frame = |condition, reasons: &[CaptureReason], at| {
                multi_reason_event(
                    channel,
                    DiagnosticSource::WindowPolicy,
                    CaptureScope::Monitor(1),
                    condition,
                    reasons,
                    at,
                )
            };
            let redacted = |at| {
                frame(
                    CaptureCondition::PartiallyRedacted,
                    &[
                        CaptureReason::ExcludedBackground,
                        CaptureReason::ContentScreeningRedacted,
                    ],
                    at,
                )
            };
            let cropped = |at| {
                frame(
                    CaptureCondition::ActiveWindowOnly,
                    &[CaptureReason::ExcludedBackground],
                    at,
                )
            };
            diagnostics.observe_at(cropped(0), 0);
            diagnostics.observe_at(redacted(5_000), 5_000);
            assert_eq!(diagnostics.pending.len(), 2, "{channel:?}");
            // Redacted and cropped frames alternating keep one interval.
            for (index, at) in (10_000..=120_000).step_by(5_000).enumerate() {
                let event = if index % 3 == 2 {
                    redacted(at)
                } else {
                    cropped(at)
                };
                diagnostics.observe_at(event, at);
            }
            diagnostics.observe_at(redacted(122_000), 122_000);
            assert_eq!(diagnostics.pending.len(), 2, "{channel:?}");
            // Cropped frames close it only after the closing dwell.
            for at in (125_000..185_000).step_by(5_000) {
                diagnostics.observe_at(cropped(at), at);
            }
            assert_eq!(diagnostics.pending.len(), 2, "{channel:?}");
            diagnostics.observe_at(cropped(185_000), 185_000);
            assert_eq!(diagnostics.pending.len(), 3, "{channel:?}");
            let close = diagnostics.pending.back().unwrap();
            assert_eq!(close.condition, CaptureCondition::ActiveWindowOnly);
            assert_eq!(close.since_ms, 125_000);
            // A non-routine pause after partial redaction stays immediate.
            diagnostics.observe_at(redacted(190_000), 190_000);
            diagnostics.observe_at(
                frame(
                    CaptureCondition::Redacted,
                    &[CaptureReason::ExcludedForeground],
                    190_100,
                ),
                190_100,
            );
            assert_eq!(diagnostics.pending.len(), 5, "{channel:?}");
        }
    }

    #[test]
    fn clean_and_cropped_frames_are_one_redaction_close() {
        let mut diagnostics = Diagnostics::default();
        let frame = |condition, reasons: &[CaptureReason], at| {
            multi_reason_event(
                CaptureChannel::Ocr,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(1),
                condition,
                reasons,
                at,
            )
        };
        let clean = |at| frame(CaptureCondition::Admitted, &[CaptureReason::GateOpen], at);
        let cropped = |at| {
            frame(
                CaptureCondition::ActiveWindowOnly,
                &[CaptureReason::ExcludedBackground],
                at,
            )
        };
        diagnostics.observe_at(clean(0), 0);
        diagnostics.observe_at(
            frame(
                CaptureCondition::PartiallyRedacted,
                &[
                    CaptureReason::ExcludedBackground,
                    CaptureReason::ContentScreeningRedacted,
                ],
                5_000,
            ),
            5_000,
        );
        // Clean and cropped frames alternate: the wait runs from the first.
        for at in (10_000..70_000).step_by(5_000) {
            let event = if (at / 5_000) % 2 == 0 {
                clean(at)
            } else {
                cropped(at)
            };
            diagnostics.observe_at(event, at);
        }
        assert_eq!(diagnostics.pending.len(), 2);
        // Confirmed by a clean frame, the close still reports the crop seen
        // during the wait, from the first onset.
        diagnostics.observe_at(clean(70_000), 70_000);
        assert_eq!(diagnostics.pending.len(), 3);
        let close = diagnostics.pending.back().unwrap();
        assert_eq!(close.condition, CaptureCondition::ActiveWindowOnly);
        assert_eq!(close.since_ms, 10_000);
        assert_eq!(close.observed_at_ms, 70_000);
        // The clean run then publishes after its own dwell.
        diagnostics.observe_at(clean(71_000), 71_000);
        diagnostics.observe_at(clean(72_000), 72_000);
        assert_eq!(diagnostics.pending.len(), 4);
        let reopened = diagnostics.pending.back().unwrap();
        assert_eq!(reopened.condition, CaptureCondition::Admitted);
        assert_eq!(reopened.since_ms, 70_000);
        assert_eq!(reopened.previous_since_ms, Some(10_000));
        let redacted = |at| {
            frame(
                CaptureCondition::PartiallyRedacted,
                &[
                    CaptureReason::ExcludedBackground,
                    CaptureReason::ContentScreeningRedacted,
                ],
                at,
            )
        };
        // A redacted frame during the wait forgets the crop seen before it.
        diagnostics.observe_at(redacted(80_000), 80_000);
        diagnostics.observe_at(clean(85_000), 85_000);
        diagnostics.observe_at(cropped(90_000), 90_000);
        diagnostics.observe_at(redacted(95_000), 95_000);
        for at in (100_000..=160_000).step_by(5_000) {
            diagnostics.observe_at(clean(at), at);
        }
        assert_eq!(diagnostics.pending.len(), 6);
        let close = diagnostics.pending.back().unwrap();
        assert_eq!(close.condition, CaptureCondition::Admitted);
        assert_eq!(close.since_ms, 100_000);
        // Confirmed by a crop after a clean start, the close reports the
        // latest crop's reasons with the family's first onset.
        diagnostics.observe_at(redacted(170_000), 170_000);
        diagnostics.observe_at(clean(175_000), 175_000);
        diagnostics.observe_at(cropped(180_000), 180_000);
        let maximised = |at| {
            frame(
                CaptureCondition::ActiveWindowOnly,
                &[CaptureReason::MaximisedWindowOnly],
                at,
            )
        };
        for at in (185_000..=235_000).step_by(5_000) {
            diagnostics.observe_at(maximised(at), at);
        }
        assert_eq!(diagnostics.pending.len(), 8);
        let close = diagnostics.pending.back().unwrap();
        assert_eq!(close.condition, CaptureCondition::ActiveWindowOnly);
        assert_eq!(close.reasons, [CaptureReason::MaximisedWindowOnly]);
        assert_eq!(close.since_ms, 175_000);
    }

    #[test]
    fn cropped_close_survives_one_churn_frame_and_extra_reasons_stay_immediate() {
        let mut diagnostics = Diagnostics::default();
        let frame = |condition, reasons: &[CaptureReason], at| {
            multi_reason_event(
                CaptureChannel::Screen,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(1),
                condition,
                reasons,
                at,
            )
        };
        let redacted = |at| {
            frame(
                CaptureCondition::PartiallyRedacted,
                &[
                    CaptureReason::ExcludedBackground,
                    CaptureReason::ContentScreeningRedacted,
                ],
                at,
            )
        };
        let cropped = |at| {
            frame(
                CaptureCondition::ActiveWindowOnly,
                &[CaptureReason::ExcludedBackground],
                at,
            )
        };
        diagnostics.observe_at(cropped(0), 0);
        diagnostics.observe_at(redacted(5_000), 5_000);
        diagnostics.observe_at(cropped(10_000), 10_000);
        // One foreground-churn frame neither restarts nor moves the close.
        diagnostics.observe_at(
            frame(
                CaptureCondition::Redacted,
                &[CaptureReason::ForegroundChanged],
                20_000,
            ),
            20_000,
        );
        for at in (30_000..70_000).step_by(5_000) {
            diagnostics.observe_at(cropped(at), at);
        }
        assert_eq!(diagnostics.pending.len(), 2);
        diagnostics.observe_at(cropped(70_000), 70_000);
        assert_eq!(diagnostics.pending.len(), 3);
        assert_eq!(diagnostics.pending.back().unwrap().since_ms, 10_000);
        // A crop carrying a non-routine reason after partial redaction is a
        // new finding and publishes at once.
        diagnostics.observe_at(redacted(75_000), 75_000);
        diagnostics.observe_at(
            frame(
                CaptureCondition::ActiveWindowOnly,
                &[
                    CaptureReason::ExcludedBackground,
                    CaptureReason::UiaWalkTimeout,
                ],
                75_100,
            ),
            75_100,
        );
        assert_eq!(diagnostics.pending.len(), 5);
    }

    #[test]
    fn added_reason_inside_partial_redaction_publishes_at_once() {
        // A UIA failure on a fail-open window appears inside an open interval.
        let mut diagnostics = Diagnostics::default();
        let screen = |condition, reasons: &[CaptureReason], at| {
            multi_reason_event(
                CaptureChannel::Screen,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(5),
                condition,
                reasons,
                at,
            )
        };
        let pii = [CaptureReason::PiiTextRedaction];
        let failing = [
            CaptureReason::PiiTextRedaction,
            CaptureReason::UiaWalkTimeout,
            CaptureReason::AccessibilityFailOpenScreened,
        ];
        diagnostics.observe_at(
            screen(CaptureCondition::Admitted, &[CaptureReason::GateOpen], 0),
            0,
        );
        diagnostics.observe_at(screen(CaptureCondition::PartiallyRedacted, &pii, 10), 10);
        diagnostics.observe_at(
            screen(CaptureCondition::PartiallyRedacted, &failing, 5_000),
            5_000,
        );
        assert_eq!(diagnostics.pending.len(), 3);
        assert!(diagnostics
            .pending
            .back()
            .unwrap()
            .reasons
            .contains(&CaptureReason::UiaWalkTimeout));
        // Alternating with the narrower state does not add rows per frame.
        for at in (10_000..60_000).step_by(5_000) {
            let reasons = if at % 10_000 == 0 {
                &pii[..]
            } else {
                &failing[..]
            };
            diagnostics.observe_at(screen(CaptureCondition::PartiallyRedacted, reasons, at), at);
        }
        assert_eq!(diagnostics.pending.len(), 3);

        // Pointer: a password-probe failure after a password-field redaction.
        let mut diagnostics = Diagnostics::default();
        let pointer = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Pointer,
                DiagnosticSource::Redaction,
                CaptureScope::Global,
                condition,
                reason,
                at,
            )
        };
        diagnostics.observe_at(
            pointer(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
            0,
        );
        diagnostics.observe_at(
            pointer(
                CaptureCondition::PartiallyRedacted,
                CaptureReason::PasswordField,
                10,
            ),
            10,
        );
        diagnostics.observe_at(
            pointer(
                CaptureCondition::PartiallyRedacted,
                CaptureReason::InputCheckUnavailable,
                20,
            ),
            20,
        );
        assert_eq!(diagnostics.pending.len(), 3);
        assert_eq!(
            diagnostics.pending.back().unwrap().reasons,
            [CaptureReason::InputCheckUnavailable]
        );
    }

    #[test]
    fn window_churn_after_partial_redaction_uses_the_one_second_dwell() {
        let mut diagnostics = Diagnostics::default();
        let screen = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Screen,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(6),
                condition,
                reason,
                at,
            )
        };
        let redacted = |at| {
            screen(
                CaptureCondition::PartiallyRedacted,
                CaptureReason::ContentScreeningRedacted,
                at,
            )
        };
        let churn = |at| {
            screen(
                CaptureCondition::Redacted,
                CaptureReason::ForegroundChanged,
                at,
            )
        };
        diagnostics.observe_at(
            screen(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
            0,
        );
        diagnostics.observe_at(redacted(10), 10);
        // One withheld frame between redacted frames is absorbed.
        diagnostics.observe_at(churn(500), 500);
        diagnostics.observe_at(redacted(700), 700);
        assert_eq!(diagnostics.pending.len(), 2);
        // Sustained withheld frames close the interval after one second.
        diagnostics.observe_at(churn(1_000), 1_000);
        diagnostics.observe_at(churn(2_000), 2_000);
        assert_eq!(diagnostics.pending.len(), 3);
        let published = diagnostics.pending.back().unwrap();
        assert_eq!(published.condition, CaptureCondition::Redacted);
        assert_eq!(published.since_ms, 1_000);
        assert_eq!(published.previous_since_ms, Some(10));
    }

    #[test]
    fn input_window_policy_recovery_uses_the_shared_dwell() {
        // The UI recorder's per-input-event shape: Global keyboard, clipboard
        // and pointer window policy, excluded foreground then the open gate.
        for channel in [
            CaptureChannel::Keyboard,
            CaptureChannel::Clipboard,
            CaptureChannel::Pointer,
        ] {
            let mut diagnostics = Diagnostics::default();
            let input = |condition, reason, at| {
                simulated_event(
                    channel,
                    DiagnosticSource::WindowPolicy,
                    CaptureScope::Global,
                    condition,
                    reason,
                    at,
                )
            };
            let excluded = |at| {
                input(
                    CaptureCondition::Suppressed,
                    CaptureReason::ExcludedForeground,
                    at,
                )
            };
            let open = |at| input(CaptureCondition::Admitted, CaptureReason::GateOpen, at);
            diagnostics.observe_at(excluded(0), 0);
            diagnostics.observe_at(open(100), 100);
            diagnostics.observe_at(excluded(200), 200);
            assert_eq!(diagnostics.pending.len(), 1, "{channel:?}");
            diagnostics.observe_at(open(1_000), 1_000);
            diagnostics.observe_at(open(1_999), 1_999);
            assert_eq!(diagnostics.pending.len(), 1, "{channel:?}");
            diagnostics.observe_at(open(2_000), 2_000);
            assert_eq!(diagnostics.pending.len(), 2, "{channel:?}");
            assert_eq!(diagnostics.pending.back().unwrap().since_ms, 1_000);
            // Returning to the excluded foreground is immediate.
            diagnostics.observe_at(excluded(2_100), 2_100);
            assert_eq!(diagnostics.pending.len(), 3, "{channel:?}");
        }
    }

    #[test]
    fn recurring_suppression_restarts_only_after_admission_lasted_the_dwell() {
        let mut diagnostics = Diagnostics::default();
        let input = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                condition,
                reason,
                at,
            )
        };
        let failed = |at| {
            input(
                CaptureCondition::Suppressed,
                CaptureReason::InputFocusOwnershipFailed,
                at,
            )
        };
        let open = |at| input(CaptureCondition::Admitted, CaptureReason::GateOpen, at);
        // A stalled probe: no observation in the gap, so the live suppression
        // persisted and is confirmed with its first onset, never shortened.
        diagnostics.observe_at(open(0), 0);
        diagnostics.observe_at(failed(100), 100);
        diagnostics.observe_at(failed(1_500), 1_500);
        assert_eq!(diagnostics.pending.len(), 2);
        let published = diagnostics.pending.back().unwrap();
        assert_eq!(published.since_ms, 100);
        assert_eq!(published.observed_at_ms, 1_500);
        // Admission held for less than the dwell (900-1_500) belongs to the
        // span, which has then lasted the dwell from its first onset.
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe_at(open(0), 0);
        diagnostics.observe_at(failed(100), 100);
        diagnostics.observe_at(open(900), 900);
        diagnostics.observe_at(failed(1_500), 1_500);
        assert_eq!(diagnostics.pending.len(), 2);
        let published = diagnostics.pending.back().unwrap();
        assert_eq!(published.since_ms, 100);
        assert_eq!(published.observed_at_ms, 1_500);
        // Admission held for the dwell: the later failure is a new episode.
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe_at(open(0), 0);
        diagnostics.observe_at(failed(100), 100);
        for at in (200..1_500).step_by(200) {
            diagnostics.observe_at(open(at), at);
        }
        diagnostics.observe_at(failed(1_500), 1_500);
        assert_eq!(diagnostics.pending.len(), 1);
        diagnostics.observe_at(failed(2_500), 2_500);
        assert_eq!(diagnostics.pending.len(), 2);
        assert_eq!(diagnostics.pending.back().unwrap().since_ms, 1_500);
    }

    #[test]
    fn stalled_probe_suppression_is_confirmed_with_its_first_onset() {
        let input = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                condition,
                reason,
                at,
            )
        };
        let open = |at| input(CaptureCondition::Admitted, CaptureReason::GateOpen, at);
        let suppressed = |reasons: &[CaptureReason], at| {
            multi_reason_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                CaptureCondition::Suppressed,
                reasons,
                at,
            )
        };
        let owner = [CaptureReason::InputFocusOwnershipFailed];
        let stale = [CaptureReason::InputCheckStale];
        // Keys typed during the stall arrive as stale rejections: a changed
        // reason set confirms the suppression from its first onset.
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe_at(open(0), 0);
        diagnostics.observe_at(suppressed(&owner, 100), 100);
        diagnostics.observe_at(suppressed(&stale, 1_500), 1_500);
        assert_eq!(diagnostics.pending.len(), 2);
        let row = diagnostics.pending.back().unwrap();
        assert_eq!(row.since_ms, 100);
        assert_eq!(row.reasons, stale);
        // The same stall followed by admission is not hidden.
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe_at(open(0), 0);
        diagnostics.observe_at(suppressed(&owner, 100), 100);
        diagnostics.observe_at(suppressed(&stale, 1_500), 1_500);
        diagnostics.observe_at(open(1_525), 1_525);
        diagnostics.observe_at(open(2_600), 2_600);
        assert!(diagnostics
            .pending
            .iter()
            .any(|row| row.condition == CaptureCondition::Suppressed && row.since_ms == 100));
        assert_eq!(
            diagnostics.pending.back().unwrap().condition,
            CaptureCondition::Admitted
        );
        // One rejected poll, a stall, then admission: the suppression is
        // published at the return, and recovery follows after the dwell.
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe_at(open(0), 0);
        diagnostics.observe_at(suppressed(&owner, 100), 100);
        diagnostics.observe_at(open(1_500), 1_500);
        assert_eq!(diagnostics.pending.len(), 2);
        let row = diagnostics.pending.back().unwrap();
        assert_eq!(row.condition, CaptureCondition::Suppressed);
        assert_eq!(row.since_ms, 100);
        assert_eq!(row.observed_at_ms, 1_500);
        assert_eq!(row.previous_since_ms, Some(0));
        diagnostics.observe_at(open(2_499), 2_499);
        assert_eq!(diagnostics.pending.len(), 2);
        diagnostics.observe_at(open(2_500), 2_500);
        assert_eq!(diagnostics.pending.len(), 3);
        let recovery = diagnostics.pending.back().unwrap();
        assert_eq!(recovery.condition, CaptureCondition::Admitted);
        assert_eq!(recovery.since_ms, 1_500);
        assert_eq!(recovery.previous_since_ms, Some(100));
    }

    #[derive(Clone, Copy)]
    enum Poll {
        Open,
        Reject(&'static [CaptureReason]),
        Fail,
        Stop,
    }

    #[test]
    fn transient_input_suppression_follows_the_live_record_across_stalls() {
        use CaptureCondition::{Admitted, Failed, Stopped, Suppressed};
        use Poll::{Fail, Open, Reject, Stop};
        const OPEN: &[CaptureReason] = &[CaptureReason::GateOpen];
        const OWNER: &[CaptureReason] = &[CaptureReason::InputFocusOwnershipFailed];
        const STALE: &[CaptureReason] = &[CaptureReason::InputCheckStale];
        const GENERATION: &[CaptureReason] = &[CaptureReason::InputGenerationChanged];
        const PASSWORD: &[CaptureReason] =
            &[CaptureReason::InputCheckStale, CaptureReason::PasswordField];
        const FAIL: &[CaptureReason] = &[CaptureReason::InputWorkerInitializationFailed];
        const STOP: &[CaptureReason] = &[CaptureReason::SessionStopped];
        let shape = |poll| match poll {
            Open => (Admitted, OPEN),
            Reject(reasons) => (Suppressed, reasons),
            Fail => (Failed, FAIL),
            Stop => (Stopped, STOP),
        };
        // Continuous 25 ms polls, as the producer emits them without a stall.
        let polls = |from: u64, to: u64, poll: Poll| -> Vec<(u64, Poll)> {
            (from..=to).step_by(25).map(|at| (at, poll)).collect()
        };
        // Expected rows after the initial open gate at 0: condition, reasons,
        // since_ms, observed_at_ms, previous_since_ms. Each case notes the
        // live record (an observation's state lasts until the next one).
        type Row = (CaptureCondition, &'static [CaptureReason], u64, u64, u64);
        let cases: Vec<(&str, Vec<(u64, Poll)>, Vec<Row>)> = vec![
            (
                // Suppressed 100-900, admitted 50 ms, suppressed from 950.
                "F1: flap, stall, suppression continues",
                vec![
                    (100, Reject(OWNER)),
                    (900, Open),
                    (950, Reject(OWNER)),
                    (2_500, Reject(STALE)),
                    (2_600, Reject(STALE)),
                    (3_500, Reject(STALE)),
                ],
                vec![(Suppressed, STALE, 100, 2_500, 0)],
            ),
            (
                // As above, admitted again from 2_525.
                "F1: flap, stall, admission",
                vec![
                    (100, Reject(OWNER)),
                    (900, Open),
                    (950, Reject(OWNER)),
                    (2_500, Reject(STALE)),
                    (2_525, Open),
                    (3_525, Open),
                ],
                vec![
                    (Suppressed, STALE, 100, 2_500, 0),
                    (Admitted, OPEN, 2_525, 3_525, 100),
                ],
            ),
            (
                // Suppressed 100-2_500 apart from 900-950, admitted after.
                "F1: flap, stall, admitted poll",
                vec![
                    (100, Reject(OWNER)),
                    (900, Open),
                    (950, Reject(OWNER)),
                    (2_500, Open),
                    (3_500, Open),
                ],
                vec![
                    (Suppressed, OWNER, 100, 2_500, 0),
                    (Admitted, OPEN, 2_500, 3_500, 100),
                ],
            ),
            (
                // Suppressed 100-5_000, then stopped.
                "F2: stall, stop",
                vec![(100, Reject(OWNER)), (5_000, Stop)],
                vec![
                    (Suppressed, OWNER, 100, 5_000, 0),
                    (Stopped, STOP, 5_000, 5_000, 100),
                ],
            ),
            (
                "F2: stall, failure",
                vec![(100, Reject(OWNER)), (1_500, Fail)],
                vec![
                    (Suppressed, OWNER, 100, 1_500, 0),
                    (Failed, FAIL, 1_500, 1_500, 100),
                ],
            ),
            (
                "F2: stall, password field",
                vec![(100, Reject(OWNER)), (1_500, Reject(PASSWORD))],
                vec![
                    (Suppressed, OWNER, 100, 1_500, 0),
                    (Suppressed, PASSWORD, 1_500, 1_500, 100),
                ],
            ),
            (
                "F2: flap, stall, stop",
                vec![
                    (100, Reject(OWNER)),
                    (900, Open),
                    (950, Reject(OWNER)),
                    (5_000, Stop),
                ],
                vec![
                    (Suppressed, OWNER, 100, 5_000, 0),
                    (Stopped, STOP, 5_000, 5_000, 100),
                ],
            ),
            (
                // Suppressed only 100-150: sub-dwell, admitted across the stall.
                "F2: sub-dwell rejection, stall, stop",
                vec![(100, Reject(OWNER)), (150, Open), (5_000, Stop)],
                vec![(Stopped, STOP, 5_000, 5_000, 0)],
            ),
            (
                // Admitted until 1_500 (the poll reports the stall's stale
                // rejections), suppressed 1_500-1_525.
                "F3: stall from admission, one stale poll",
                vec![
                    (100, Open),
                    (1_500, Reject(STALE)),
                    (1_525, Open),
                    (2_525, Open),
                ],
                vec![
                    (Suppressed, STALE, 1_500, 1_500, 0),
                    (Admitted, OPEN, 1_525, 2_525, 1_500),
                ],
            ),
            (
                "F3: the same stale poll without a stall",
                [
                    polls(25, 1_475, Open),
                    vec![(1_500, Reject(STALE))],
                    polls(1_525, 3_000, Open),
                ]
                .concat(),
                vec![],
            ),
            (
                "T1: stall, changed transient reason",
                vec![(100, Reject(OWNER)), (1_500, Reject(STALE))],
                vec![(Suppressed, STALE, 100, 1_500, 0)],
            ),
            (
                "T2: one rejected poll, stall, admission",
                vec![
                    (100, Reject(OWNER)),
                    (1_500, Open),
                    (2_499, Open),
                    (2_500, Open),
                ],
                vec![
                    (Suppressed, OWNER, 100, 1_500, 0),
                    (Admitted, OPEN, 1_500, 2_500, 100),
                ],
            ),
            (
                "R1: stall, same rejection",
                vec![(100, Reject(OWNER)), (1_500, Reject(OWNER))],
                vec![(Suppressed, OWNER, 100, 1_500, 0)],
            ),
            (
                "repeated stalls",
                vec![
                    (100, Reject(OWNER)),
                    (1_500, Reject(OWNER)),
                    (1_525, Open),
                    (2_525, Open),
                    (2_550, Reject(OWNER)),
                    (4_000, Open),
                    (5_000, Open),
                    (5_025, Open),
                    (6_500, Reject(STALE)),
                ],
                vec![
                    (Suppressed, OWNER, 100, 1_500, 0),
                    (Admitted, OPEN, 1_525, 2_525, 100),
                    (Suppressed, OWNER, 2_550, 4_000, 1_525),
                    (Admitted, OPEN, 4_000, 5_000, 2_550),
                    (Suppressed, STALE, 6_500, 6_500, 4_000),
                ],
            ),
            (
                "stall during a reason change",
                vec![
                    (100, Reject(OWNER)),
                    (400, Reject(GENERATION)),
                    (2_000, Reject(STALE)),
                ],
                vec![(Suppressed, STALE, 100, 2_000, 0)],
            ),
            (
                // The row carries the reasons the live record held last.
                "stall during a reason change, admitted poll",
                vec![
                    (100, Reject(OWNER)),
                    (400, Reject(GENERATION)),
                    (2_000, Open),
                    (3_000, Open),
                ],
                vec![
                    (Suppressed, GENERATION, 100, 2_000, 0),
                    (Admitted, OPEN, 2_000, 3_000, 100),
                ],
            ),
            (
                // A held cause change inside a published suppression.
                "stall during a held reason change",
                [
                    polls(100, 1_100, Reject(OWNER)),
                    vec![(1_125, Reject(STALE)), (2_500, Reject(STALE))],
                ]
                .concat(),
                vec![
                    (Suppressed, OWNER, 100, 1_100, 0),
                    (Suppressed, STALE, 1_125, 2_500, 100),
                ],
            ),
            (
                "continual flapping",
                (100..=1_100)
                    .step_by(50)
                    .map(|at| (at, if at % 100 == 0 { Reject(OWNER) } else { Open }))
                    .collect(),
                vec![(Suppressed, OWNER, 100, 1_100, 0)],
            ),
            (
                "sub-dwell flicker",
                [
                    vec![
                        (100, Reject(OWNER)),
                        (150, Open),
                        (300, Reject(OWNER)),
                        (325, Open),
                    ],
                    polls(350, 3_000, Open),
                ]
                .concat(),
                vec![],
            ),
            (
                // Suppressed 100-125, admitted across the stall until 1_500.
                "stall inside an admitted gap",
                vec![
                    (100, Reject(OWNER)),
                    (125, Open),
                    (1_500, Reject(OWNER)),
                    (1_525, Open),
                    (2_525, Open),
                ],
                vec![
                    (Suppressed, OWNER, 1_500, 1_500, 0),
                    (Admitted, OPEN, 1_525, 2_525, 1_500),
                ],
            ),
        ];
        for (name, observations, expected) in cases {
            let observations: Vec<(u64, Poll)> =
                std::iter::once((0, Open)).chain(observations).collect();
            let mut diagnostics = Diagnostics::default();
            for &(at, poll) in &observations {
                let (condition, reasons) = shape(poll);
                diagnostics.observe_at(
                    multi_reason_event(
                        CaptureChannel::Keyboard,
                        DiagnosticSource::InputPrivacy,
                        CaptureScope::Global,
                        condition,
                        reasons,
                        at,
                    ),
                    at,
                );
            }
            let rows: Vec<&CaptureDiagnostic> = diagnostics.pending.iter().collect();
            assert_eq!(rows.len(), expected.len() + 1, "{name}: {rows:#?}");
            assert_eq!(rows[0].condition, Admitted, "{name}");
            for (row, &(condition, reasons, since, observed_at, previous)) in
                rows[1..].iter().zip(&expected)
            {
                let mut reasons = reasons.to_vec();
                reasons.sort_unstable();
                assert_eq!(
                    (
                        row.condition,
                        &row.reasons,
                        row.since_ms,
                        row.observed_at_ms,
                        row.previous_since_ms
                    ),
                    (condition, &reasons, since, observed_at, Some(previous)),
                    "{name}"
                );
            }
            // Against the live record: every row starts at an observation of
            // its condition, is confirmed no earlier than it starts, closes the
            // previous row, and is never published twice.
            for row in &rows {
                assert!(row.since_ms <= row.observed_at_ms, "{name}");
                assert!(
                    observations
                        .iter()
                        .any(|&(at, poll)| at == row.since_ms && shape(poll).0 == row.condition),
                    "{name}: onset {} not held by the live record",
                    row.since_ms
                );
            }
            for pair in rows.windows(2) {
                assert_eq!(pair[1].previous_since_ms, Some(pair[0].since_ms), "{name}");
                assert!(pair[0].since_ms <= pair[1].since_ms, "{name}");
                assert!(!same_state(pair[0], pair[1]), "{name}: published twice");
            }
        }
    }

    #[test]
    fn routine_excursion_does_not_restart_or_hide_behind_the_redaction_close() {
        let screen = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Screen,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(7),
                condition,
                reason,
                at,
            )
        };
        let clean = |at| screen(CaptureCondition::Admitted, CaptureReason::GateOpen, at);
        let churn = |at| {
            screen(
                CaptureCondition::Redacted,
                CaptureReason::ForegroundChanged,
                at,
            )
        };
        let open_interval = |diagnostics: &mut Diagnostics| {
            diagnostics.observe_at(clean(0), 0);
            diagnostics.observe_at(
                screen(
                    CaptureCondition::PartiallyRedacted,
                    CaptureReason::ContentScreeningRedacted,
                    1_000,
                ),
                1_000,
            );
            diagnostics.observe_at(clean(10_000), 10_000);
        };
        // One churn frame neither restarts the close nor moves its onset.
        let mut diagnostics = Diagnostics::default();
        open_interval(&mut diagnostics);
        diagnostics.observe_at(churn(40_000), 40_000);
        for at in (41_000..70_000).step_by(1_000) {
            diagnostics.observe_at(clean(at), at);
        }
        assert_eq!(diagnostics.pending.len(), 2);
        diagnostics.observe_at(clean(70_000), 70_000);
        assert_eq!(diagnostics.pending.len(), 3);
        let close = diagnostics.pending.back().unwrap();
        assert_eq!(close.condition, CaptureCondition::Admitted);
        assert_eq!(close.since_ms, 10_000);
        assert_eq!(close.previous_since_ms, Some(1_000));
        // Sustained churn publishes after one second and drops the close.
        let mut diagnostics = Diagnostics::default();
        open_interval(&mut diagnostics);
        diagnostics.observe_at(churn(40_000), 40_000);
        diagnostics.observe_at(churn(41_000), 41_000);
        assert_eq!(diagnostics.pending.len(), 3);
        assert_eq!(diagnostics.pending.back().unwrap().since_ms, 40_000);
        diagnostics.observe_at(clean(42_000), 42_000);
        diagnostics.observe_at(clean(43_000), 43_000);
        assert_eq!(diagnostics.pending.len(), 4);
        assert_eq!(diagnostics.pending.back().unwrap().since_ms, 42_000);
    }

    #[test]
    fn real_stop_or_failure_publishes_immediately_while_a_change_is_held() {
        // Redaction close held, then a stop and the reopening after it.
        let mut diagnostics = Diagnostics::default();
        let redaction = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Accessibility,
                DiagnosticSource::Redaction,
                CaptureScope::Monitor(3),
                condition,
                reason,
                at,
            )
        };
        diagnostics.observe_at(
            redaction(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
            0,
        );
        diagnostics.observe_at(
            redaction(
                CaptureCondition::PartiallyRedacted,
                CaptureReason::PiiTextRedaction,
                10,
            ),
            10,
        );
        diagnostics.observe_at(
            redaction(CaptureCondition::Admitted, CaptureReason::GateOpen, 20),
            20,
        );
        assert_eq!(diagnostics.pending.len(), 2);
        diagnostics.observe_at(
            redaction(CaptureCondition::Stopped, CaptureReason::ScreenLocked, 30),
            30,
        );
        assert_eq!(diagnostics.pending.len(), 3);
        diagnostics.observe_at(
            redaction(CaptureCondition::Admitted, CaptureReason::GateOpen, 40),
            40,
        );
        assert_eq!(diagnostics.pending.len(), 4);
        // Window churn held, then a capture failure and a disconnect.
        let mut diagnostics = Diagnostics::default();
        let window = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Screen,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(3),
                condition,
                reason,
                at,
            )
        };
        diagnostics.observe_at(
            window(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
            0,
        );
        diagnostics.observe_at(
            window(
                CaptureCondition::Redacted,
                CaptureReason::ForegroundChanged,
                10,
            ),
            10,
        );
        assert_eq!(diagnostics.pending.len(), 1);
        diagnostics.observe_at(
            window(CaptureCondition::Failed, CaptureReason::CaptureFailure, 20),
            20,
        );
        diagnostics.observe_at(
            window(
                CaptureCondition::Stopped,
                CaptureReason::MonitorDisconnected,
                30,
            ),
            30,
        );
        assert_eq!(diagnostics.pending.len(), 3);
        // Input focus churn held, then the session stops.
        let mut diagnostics = Diagnostics::default();
        let input = |condition, reason, at| {
            simulated_event(
                CaptureChannel::Keyboard,
                DiagnosticSource::InputPrivacy,
                CaptureScope::Global,
                condition,
                reason,
                at,
            )
        };
        diagnostics.observe_at(
            input(CaptureCondition::Admitted, CaptureReason::GateOpen, 0),
            0,
        );
        diagnostics.observe_at(
            input(
                CaptureCondition::Suppressed,
                CaptureReason::InputFocusOwnershipFailed,
                10,
            ),
            10,
        );
        assert_eq!(diagnostics.pending.len(), 1);
        diagnostics.observe_at(
            input(CaptureCondition::Stopped, CaptureReason::SessionStopped, 20),
            20,
        );
        assert_eq!(diagnostics.pending.len(), 2);
        assert_eq!(
            diagnostics.pending.back().unwrap().condition,
            CaptureCondition::Stopped
        );
    }

    #[test]
    fn excluded_apps_only_change_keeps_live_state_without_new_interval() {
        let mut diagnostics = Diagnostics::default();
        let window = |apps: &[&str], at| {
            let mut event = simulated_event(
                CaptureChannel::Screen,
                DiagnosticSource::WindowPolicy,
                CaptureScope::Monitor(4),
                CaptureCondition::Suppressed,
                CaptureReason::ExcludedForeground,
                at,
            );
            event.excluded_apps = apps.iter().map(|app| app.to_string()).collect();
            event
        };
        diagnostics.observe_at(window(&["synthetic-a.exe"], 0), 0);
        diagnostics.observe_at(window(&["synthetic-b.exe"], 10), 10);
        diagnostics.observe_at(
            window(&["synthetic-b.exe", "synthetic-c.exe"], 2_000),
            2_000,
        );
        assert_eq!(diagnostics.pending.len(), 1);
        assert_eq!(
            diagnostics.pending[0].excluded_apps,
            ["synthetic-a.exe".to_string()]
        );
        let current = diagnostics.current.values().next().unwrap();
        assert_eq!(
            current.excluded_apps,
            ["synthetic-b.exe", "synthetic-c.exe"]
        );
        assert_eq!(current.since_ms, 0);
        assert_eq!(current.observed_at_ms, 2_000);
    }
    #[test]
    fn repeated_check_refreshes_observation_without_new_transition() {
        let mut diagnostics = Diagnostics::default();
        let mut event = CaptureDiagnostic {
            channel: CaptureChannel::Screen,
            source: DiagnosticSource::CaptureOperation,
            scope: CaptureScope::Monitor(1),
            condition: CaptureCondition::Admitted,
            reasons: vec![CaptureReason::GateOpen],
            rules: Vec::new(),
            excluded_apps: Vec::new(),
            observed_at_ms: 10,
            since_ms: 10,
            previous_since_ms: None,
        };
        diagnostics.observe(event.clone());
        event.observed_at_ms = 20;
        event.since_ms = 20;
        diagnostics.observe(event);
        let current = diagnostics.current.values().next().unwrap();
        assert_eq!(current.observed_at_ms, 20);
        assert_eq!(current.since_ms, 10);
        assert_eq!(diagnostics.pending.len(), 1);
    }
    fn record_delivery_notice(notice: DiagnosticDeliveryNotice) {
        assert!(
            store().try_lock().is_ok(),
            "delivery reporter ran inside the store mutex"
        );
        DELIVERY_NOTICES.lock().unwrap().push(notice);
    }
    #[test]
    fn pressure_warns_before_rejection_without_polling_and_reports_recovery_and_loss() {
        let _lock = crate::test_support::global_state_lock();
        set_delivery_reporter(record_delivery_notice);
        drain();
        DELIVERY_NOTICES.lock().unwrap().clear();
        let observe_transition = |index: usize| {
            observe(
                CaptureChannel::Screen,
                DiagnosticSource::MonitorCapture,
                CaptureScope::Monitor(9010),
                if index % 2 == 0 {
                    CaptureCondition::Admitted
                } else {
                    CaptureCondition::Suppressed
                },
                vec![CaptureReason::GateOpen],
                Vec::new(),
            )
        };
        for index in 0..3276 {
            observe_transition(index);
        }
        {
            let notices = DELIVERY_NOTICES.lock().unwrap();
            assert_eq!(notices.len(), 1);
            assert_eq!(
                notices[0].condition,
                DiagnosticDeliveryCondition::NearCapacity
            );
            assert_eq!(notices[0].status.pending_observations, 3276);
            assert_eq!(notices[0].status.dropped_observations, 0);
        }
        for index in 3276..4096 {
            observe_transition(index);
        }
        assert_eq!(
            DELIVERY_NOTICES.lock().unwrap().len(),
            1,
            "unchanged pressure was repeated"
        );
        observe_transition(4096);
        observe_transition(4097);
        {
            let notices = DELIVERY_NOTICES.lock().unwrap();
            assert_eq!(notices.len(), 3);
            assert_eq!(
                notices[1].condition,
                DiagnosticDeliveryCondition::ConfirmedLoss
            );
            assert_eq!(notices[1].status.dropped_observations, 1);
            assert_eq!(notices[2].status.dropped_observations, 2);
        }
        assert_eq!(drain().len(), 4096);
        let notices = DELIVERY_NOTICES.lock().unwrap();
        let recovered = notices.last().unwrap();
        assert_eq!(recovered.condition, DiagnosticDeliveryCondition::Recovered);
        assert_eq!(recovered.status.pending_observations, 0);
        assert_eq!(recovered.status.dropped_observations, 2);
    }
    #[test]
    fn late_reporter_snapshot_retains_existing_pressure_and_confirmed_loss() {
        let mut store = Diagnostics::default();
        for index in 0..4097 {
            let mut event = fixture(CaptureChannel::Screen, index);
            if index % 2 == 0 {
                event.condition = CaptureCondition::Admitted;
            }
            store.observe(event);
        }
        let notices = store.initial_delivery_notices();
        assert_eq!(notices.len(), 2);
        assert_eq!(
            notices[0].condition,
            DiagnosticDeliveryCondition::NearCapacity
        );
        assert_eq!(
            notices[1].condition,
            DiagnosticDeliveryCondition::ConfirmedLoss
        );
        assert_eq!(notices[1].status.dropped_observations, 1);
    }
    fn fixture(channel: CaptureChannel, at: u64) -> CaptureDiagnostic {
        CaptureDiagnostic {
            channel,
            source: DiagnosticSource::WindowPolicy,
            scope: CaptureScope::Monitor(1),
            condition: CaptureCondition::Suppressed,
            reasons: vec![CaptureReason::ExcludedForeground],
            rules: Vec::new(),
            excluded_apps: Vec::new(),
            observed_at_ms: at,
            since_ms: at,
            previous_since_ms: None,
        }
    }
    #[test]
    fn changed_rule_closes_segment_without_closing_other_channels() {
        let mut store = Diagnostics::default();
        store.observe(fixture(CaptureChannel::Keyboard, 100));
        let mut event = fixture(CaptureChannel::Screen, 100);
        store.observe(event.clone());
        event.rules.push(RuleReference {
            origin: RuleOrigin::IgnoredWindows,
            index: 3,
            kind: RuleKind::AppAndTitleSubstring,
        });
        event.observed_at_ms = 200;
        event.since_ms = 200;
        store.observe(event);
        assert_eq!(store.pending.len(), 3);
        assert_eq!(store.pending.back().unwrap().previous_since_ms, Some(100));
        assert_eq!(
            store
                .current
                .get(&(
                    CaptureChannel::Keyboard,
                    DiagnosticSource::WindowPolicy,
                    CaptureScope::Monitor(1)
                ))
                .unwrap()
                .since_ms,
            100
        );
    }
    #[test]
    fn overflow_retains_queued_history_and_exposes_degradation() {
        let mut store = Diagnostics::default();
        for id in 0..4097 {
            let mut event = fixture(CaptureChannel::Screen, id as u64);
            event.scope = CaptureScope::Monitor(id);
            store.observe(event);
        }
        assert_eq!(store.pending.len(), 4096);
        assert_eq!(store.current.len(), 4096);
        assert!(store.delivery_status().near_capacity);
        assert_eq!(store.delivery_status().dropped_observations, 1);
        assert_eq!(
            store.pending.front().unwrap().scope,
            CaptureScope::Monitor(0)
        );
        assert!(degraded());
    }
    #[test]
    fn safe_shape_rejects_paths_and_messages_cannot_echo_app_metadata() {
        let mut event = fixture(CaptureChannel::Screen, 100);
        event.excluded_apps.push("C:\\private\\app.exe".into());
        assert!(!event.is_safe());
        assert!(!event.message().contains("private"));
        event.excluded_apps = vec!["excel.exe".into()];
        assert!(event.is_safe());
        assert!(!event.message().contains("excel.exe"));
    }
    #[test]
    fn intervals_deduplicate_and_close_previous_without_payloads() {
        let mut store = Diagnostics::default();
        let mut event = CaptureDiagnostic {
            channel: CaptureChannel::Screen,
            source: DiagnosticSource::MonitorCapture,
            scope: CaptureScope::Monitor(2),
            condition: CaptureCondition::Suppressed,
            reasons: vec![CaptureReason::ScreenLocked],
            rules: Vec::new(),
            excluded_apps: Vec::new(),
            observed_at_ms: 100,
            since_ms: 100,
            previous_since_ms: None,
        };
        store.observe(event.clone());
        event.observed_at_ms = 200;
        event.since_ms = 200;
        store.observe(event.clone());
        assert_eq!(store.pending.len(), 1);
        event.condition = CaptureCondition::Admitted;
        event.reasons = vec![CaptureReason::GateOpen];
        store.observe(event);
        let end = store.pending.back().unwrap();
        assert_eq!(end.previous_since_ms, Some(100));
        assert_eq!(end.observed_at_ms, 200);
        assert!(serde_json::from_str::<CaptureReason>("\"a private title\"").is_err());
    }
}
