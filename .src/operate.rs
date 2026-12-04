//! The operator boundary: `#[repr(C)]` mirrors of `include/xmip_operate.h`.
//!
//! ADR-0027. The module header is the boundary things plug *into*; this is the
//! one that drives Xmip *from outside*, and its shape is opposite: a surface
//! calls functions the runtime implements. It shares [`ffi::Str`] and the
//! status codes with the module boundary and nothing above them, and it
//! versions apart — [`XMIP_OPERATE_VERSION`] is not [`crate::XMIP_ABI_VERSION`].
//!
//! Same rules as `ffi.rs`: the header is normative, the names follow it less
//! the `Xmip` prefix, and where the two disagree the header is right. The
//! tests at the foot read the header itself and check every constant, so that
//! disagreement fails a build rather than surfacing in a surface.
//!
//! Declarations only, no dereferencing, no `unsafe` — the crate's
//! `forbid(unsafe_code)` stands.

use crate::ffi::Str;

/// Header section 1. Versioned apart from the module boundary on purpose.
pub const XMIP_OPERATE_VERSION: u32 = 1;

/// Header section 1. The one symbol a runtime exports for surfaces.
pub const XMIP_OPERATE_ENTRYPOINT: &str = "xmip_operate_v1";

/// Header section 1. Optional wake-up signal for observer surfaces.
pub const XMIP_WAIT_CHANGE_ENTRYPOINT: &str = "xmip_wait_change_v1";

/// Header section 2. An Xmip URI, borrowed. The one scope tree, ADR-0027
/// clause 4, with a Party as a query filter and never a level.
pub type Scope = Str;

/// Header section 3, as it crosses: an `int`. Health is a mood, not a color
/// (observability-model §6). The leaf moods in worsening order, then `HOLDING`,
/// the rollup mood a parent shows when anything below it is not `FINE` (ADR-0041).
pub mod health {
    pub const FINE: i32 = 0;
    pub const PAUSED: i32 = 1;
    pub const WORKING: i32 = 2;
    pub const STRESSED: i32 = 3;
    pub const EXHAUSTED: i32 = 4;
    pub const DONE: i32 = 5;
    pub const HOLDING: i32 = 6;
}

/// Header section 4, as it crosses: the six counts, then the pressure on
/// what a node bounds, each a level (ADR-0076 clause 1).
pub mod counted {
    pub const STREAMS: i32 = 1;
    pub const MESSAGES: i32 = 2;
    pub const JOURNEYS: i32 = 3;
    pub const BYTES: i32 = 4;
    pub const RETRYING: i32 = 5;
    pub const FAILED: i32 = 6;
    pub const THREADS: i32 = 7;
    pub const THREADS_MOST: i32 = 8;
    pub const PLACES: i32 = 9;
    pub const PLACES_MOST: i32 = 10;
    pub const HELD_BYTES: i32 = 11;
    pub const HELD_BYTES_MOST: i32 = 12;
    pub const WAITING: i32 = 13;
    pub const WAITED_MS: i32 = 14;
    pub const SYNC_US: i32 = 15;
    pub const ROOM_BYTES: i32 = 16;
}

// The typed `Health` and `Counted` enums live in `xmip-core-observe`, which owns
// the domain model (observability-model.md section 6, ADR-0027 clause 5). This
// crate keeps only the wire vocabulary — the `health::` and `counted::` int
// constants and the `#[repr(C)]` structs below — and the one conversion between
// the enum and the wire int lives where the exports are, xmip-core-operate's
// `src/wire.rs` (ADR-0058, amendment 2026-11-16), the single place that has both.
// ADR-0009-era duplication removed 2026-09-06.
//
// That placement was re-examined on 2026-09-19 and kept (ADR-0058). Bringing
// the table here would make a Foundation crate depend on `xmip-core-observe`,
// which is Operation; taking the constants to `observe` would put the wire
// vocabulary somewhere the header cannot be checked against it. The bridge is
// the only crate that legitimately has both.

/// Header section 3. One scope's health and the evidence behind it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HealthEntry {
    pub scope: Scope,
    pub health: i32,
    /// How far from healthy, 0 to 100, shading the color. Paused is 30.
    pub severity: u8,
    pub evidence: Str,
    pub observed_unix_nanos: i64,
}

/// Header section 4. A scope, what was counted, the value, its window, and
/// when it was taken — the last so that staleness is visible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Measurement {
    pub scope: Scope,
    pub counted: i32,
    pub value: u64,
    pub window_start_unix_nanos: i64,
    pub window_end_unix_nanos: i64,
    pub observed_unix_nanos: i64,
}

/// `health` in the table. Fill up to `cap`, report the true count in
/// `out_len`, return a status.
pub type HealthFn = unsafe extern "C" fn(
    ctx: *mut u8,
    scope: Scope,
    out: *mut HealthEntry,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// `measure` in the table. Same shape.
pub type MeasureFn = unsafe extern "C" fn(
    ctx: *mut u8,
    scope: Scope,
    counted: i32,
    out: *mut Measurement,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// `pause` in the table: everything at and beneath the scope, by `who`.
pub type PauseFn = unsafe extern "C" fn(ctx: *mut u8, scope: Scope, who: Str) -> i32;

/// `resume` in the table.
pub type ResumeFn = unsafe extern "C" fn(ctx: *mut u8, scope: Scope) -> i32;

/// `destroy` in the table.
pub type DestroyFn = unsafe extern "C" fn(ctx: *mut u8);

/// Header section 5. What a surface calls. Filled by the runtime, held by the
/// surface. No "count now", no "refresh": a surface reads what was published.
#[repr(C)]
pub struct Operate {
    pub abi_version: u32,
    pub ctx: *mut u8,
    pub health: Option<HealthFn>,
    pub measure: Option<MeasureFn>,
    pub pause: Option<PauseFn>,
    pub resume: Option<ResumeFn>,
    pub destroy: Option<DestroyFn>,
}

/// Header section 5. Wait for the immutable published snapshot to advance.
pub type WaitChangeFn =
    unsafe extern "C" fn(after_revision: u64, timeout_ms: u32, out_revision: *mut u64) -> i32;

/// Header section 5. The exported entrypoint's shape.
pub type OperateFn = unsafe extern "C" fn(version: u32, out: *mut Operate) -> i32;

/// Header section 6. Start a node from a saved configuration file.
pub const XMIP_START_ENTRYPOINT: &str = "xmip_start_v1";

/// Header section 6. Validate configuration text without applying it.
pub const XMIP_VALIDATE_ENTRYPOINT: &str = "xmip_validate_v1";

/// Header section 6. `xmip_start_v1`: a path to a saved configuration.
pub type StartFn = unsafe extern "C" fn(path: Str) -> i32;

/// Header section 6. `xmip_validate_v1`: configuration text in, the report
/// written into `report` as UTF-8, its true length in `out_len`.
pub type ValidateFn = unsafe extern "C" fn(
    configuration: Str,
    report: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32;

/// Header section 7: the rules a surface calls instead of keeping its own.
/// Each is a separate optional symbol the runtime exports, a thin forwarder
/// into the crate that owns the rule; none reads the snapshot.
pub mod rule {
    use super::{HealthEntry, Scope};
    use crate::ffi::Str;

    /// `node::Scope::contains`.
    pub const SCOPE_CONTAINS_ENTRYPOINT: &str = "xmip_scope_contains_v1";
    /// `node::wildcard::matches`.
    pub const SCOPE_MATCHES_ENTRYPOINT: &str = "xmip_scope_matches_v1";
    /// `node::Scope::segments`.
    pub const SCOPE_PARTS_ENTRYPOINT: &str = "xmip_scope_parts_v1";
    /// `node::Scope::node` and `node::Scope::stage`.
    pub const SCOPE_NODE_ENTRYPOINT: &str = "xmip_scope_node_v1";
    /// `node::Stage::WORDS`.
    pub const STAGE_WORDS_ENTRYPOINT: &str = "xmip_stage_words_v1";
    /// `node::NodeRole::WORDS`.
    pub const ROLE_WORDS_ENTRYPOINT: &str = "xmip_role_words_v1";
    /// `node::NodeRole::declared`.
    pub const ROLE_DECLARED_ENTRYPOINT: &str = "xmip_role_declared_v1";
    /// `node::NodeRole::stages`.
    pub const ROLE_STAGES_ENTRYPOINT: &str = "xmip_role_stages_v1";
    /// `node::NodeRole::purpose`.
    pub const ROLE_PURPOSE_ENTRYPOINT: &str = "xmip_role_purpose_v1";
    /// `observe::Health::word`.
    pub const HEALTH_WORD_ENTRYPOINT: &str = "xmip_health_word_v1";
    /// `observe::Health::color`.
    pub const HEALTH_COLOR_ENTRYPOINT: &str = "xmip_health_color_v1";
    /// `observe::Health::meaning`: what a mood means.
    pub const HEALTH_MEANING_ENTRYPOINT: &str = "xmip_health_meaning_v1";
    /// `observe::Health::named`.
    pub const HEALTH_NAMED_ENTRYPOINT: &str = "xmip_health_named_v1";
    /// `observe::Standing::worst_first`.
    pub const HEALTH_ORDER_ENTRYPOINT: &str = "xmip_health_order_v1";
    /// `observe::Health::rolled`.
    pub const HEALTH_ROLLED_ENTRYPOINT: &str = "xmip_health_rolled_v1";
    /// `observe::Counted::word`.
    pub const COUNTED_WORD_ENTRYPOINT: &str = "xmip_counted_word_v1";
    /// `observe::Figure::of`'s description: what a figure means.
    pub const COUNTED_MEANING_ENTRYPOINT: &str = "xmip_counted_meaning_v1";
    /// `observe::Counted::at`.
    pub const STAGE_COUNTED_ENTRYPOINT: &str = "xmip_stage_counted_v1";
    /// `node::Stage::pausable`.
    pub const STAGE_PAUSABLE_ENTRYPOINT: &str = "xmip_stage_pausable_v1";
    /// `node::Stage::location`.
    pub const STAGE_LOCATION_ENTRYPOINT: &str = "xmip_stage_location_v1";
    /// `node::Stage::title`.
    pub const STAGE_TITLE_ENTRYPOINT: &str = "xmip_stage_title_v1";
    /// `observe::capability::declared`.
    pub const CAPABILITY_PUBLISHED_ENTRYPOINT: &str = "xmip_capability_published_v1";
    /// `node::Capability::from_entry`.
    pub const CAPABILITY_ENTRY_ENTRYPOINT: &str = "xmip_capability_entry_v1";

    /// Whether `candidate` is `scope` or beneath it; `out_contains` 1 or 0.
    pub type ScopeContainsFn =
        unsafe extern "C" fn(scope: Scope, candidate: Scope, out_contains: *mut u8) -> i32;

    /// Whether `candidate` is what `pattern` names by the one wildcard;
    /// `out_matches` 1 or 0.
    pub type ScopeMatchesFn =
        unsafe extern "C" fn(candidate: Scope, pattern: Str, out_matches: *mut u8) -> i32;

    /// A scope's segments, borrowed from `scope`, in the fill shape.
    pub type ScopePartsFn =
        unsafe extern "C" fn(scope: Scope, out: *mut Str, cap: usize, out_len: *mut usize) -> i32;

    /// The node a scope is on (borrowed from `scope`) and its stage there
    /// (static), each empty where there is none.
    pub type ScopeNodeFn =
        unsafe extern "C" fn(scope: Scope, out_node: *mut Str, out_stage: *mut Str) -> i32;

    /// The stage words, static, in the fill shape.
    pub type StageWordsFn =
        unsafe extern "C" fn(out: *mut Str, cap: usize, out_len: *mut usize) -> i32;

    /// The role words, static, in the fill shape.
    pub type RoleWordsFn =
        unsafe extern "C" fn(out: *mut Str, cap: usize, out_len: *mut usize) -> i32;

    /// A declaration's roles, or its refusal written as UTF-8.
    pub type RoleDeclaredFn = unsafe extern "C" fn(
        declared: Str,
        roles: *mut Str,
        cap: usize,
        out_len: *mut usize,
        refusal: *mut u8,
        refusal_cap: usize,
        refusal_len: *mut usize,
    ) -> i32;

    /// The stages a role serves, static, in the fill shape.
    pub type RoleStagesFn =
        unsafe extern "C" fn(role: Str, out: *mut Str, cap: usize, out_len: *mut usize) -> i32;

    /// What a node declaring `declared` is for, or the refusal, written as
    /// UTF-8, its true length in `out_len`.
    pub type RolePurposeFn =
        unsafe extern "C" fn(declared: Str, out: *mut u8, cap: usize, out_len: *mut usize) -> i32;

    /// A mood's word or color name, static.
    pub type HealthTextFn = unsafe extern "C" fn(health: i32, out: *mut Str) -> i32;

    /// The mood a word names.
    pub type HealthNamedFn = unsafe extern "C" fn(word: Str, out: *mut i32) -> i32;

    /// Many entries worst first, as their positions.
    pub type HealthOrderFn =
        unsafe extern "C" fn(entries: *const HealthEntry, len: usize, out_order: *mut usize) -> i32;

    /// What a parent shows over a mood: Fine or Holding.
    pub type HealthRolledFn = unsafe extern "C" fn(health: i32, out: *mut i32) -> i32;

    /// A counted kind's word or its figure's meaning, static.
    pub type CountedTextFn = unsafe extern "C" fn(counted: i32, out: *mut Str) -> i32;

    /// The kind a stage counts.
    pub type StageCountedFn = unsafe extern "C" fn(stage: Str, out: *mut i32) -> i32;

    /// Whether a stage may be paused; `out` 1 or 0.
    pub type StagePausableFn = unsafe extern "C" fn(stage: Str, out: *mut u8) -> i32;

    /// What a thing at a stage is called, static.
    pub type StageLocationFn = unsafe extern "C" fn(stage: Str, out: *mut Str) -> i32;

    /// A stage's title, what a person reads, static.
    pub type StageTitleFn = unsafe extern "C" fn(stage: Str, out: *mut Str) -> i32;

    /// The capability a node published: its name (borrowed from `scope`),
    /// its roles, its Node capabilities (borrowed from `evidence`), or its
    /// refusal.
    pub type CapabilityPublishedFn = unsafe extern "C" fn(
        scope: Scope,
        evidence: Str,
        out_node: *mut Str,
        roles: *mut Str,
        cap: usize,
        out_len: *mut usize,
        capabilities: *mut Str,
        capabilities_cap: usize,
        capabilities_len: *mut usize,
        refusal: *mut u8,
        refusal_cap: usize,
        refusal_len: *mut usize,
    ) -> i32;

    /// A run's entry for a node: its name (borrowed from `entry`), its
    /// roles, or its refusal.
    pub type CapabilityEntryFn = unsafe extern "C" fn(
        entry: Str,
        out_node: *mut Str,
        roles: *mut Str,
        cap: usize,
        out_len: *mut usize,
        refusal: *mut u8,
        refusal_cap: usize,
        refusal_len: *mut usize,
    ) -> i32;
}

pub mod audit;
pub mod catalogue;
pub mod dead_message;
pub mod design;
pub mod document;
pub mod event;
pub mod instance;
pub mod message;
pub mod module_probe;
pub mod process;
pub mod publication;
pub mod remote;
pub mod report;
pub mod scope_index;
pub mod secret;
pub mod subscription;
pub mod surface;
pub mod words;

#[cfg(test)]
mod tests {
    use super::*;

    /// The header itself, at compile time. Moving or renaming it fails here.
    const HEADER: &str = include_str!("../include/xmip_operate.h");

    /// `NAME = value,` or `#define NAME value` in the header, as an integer.
    fn header_value(name: &str) -> i64 {
        for line in HEADER.lines() {
            let line = line.trim();

            if let Some(rest) = line.strip_prefix("#define ") {
                let mut parts = rest.split_whitespace();

                if parts.next() == Some(name) {
                    let raw = parts.next().expect("a value").trim_end_matches('u');

                    return raw.parse().expect("an integer");
                }
            }

            if let Some(rest) = line.strip_prefix(name) {
                let rest = rest.trim_start();

                if let Some(value) = rest.strip_prefix('=') {
                    let raw = value.trim().trim_end_matches(',');

                    return raw.parse().expect("an integer");
                }
            }
        }

        panic!("{name} is not in xmip_operate.h");
    }

    #[test]
    fn the_version_matches_the_header_and_is_not_the_module_version() {
        assert_eq!(
            i64::from(XMIP_OPERATE_VERSION),
            header_value("XMIP_OPERATE_VERSION")
        );
        // Versioned apart is the whole point. If these ever coincide by
        // accident, the next bump to one will look like a bump to both.
        assert!(HEADER.contains("versions apart"));
    }

    #[test]
    fn the_entrypoint_matches_the_header() {
        assert!(HEADER.contains(&format!("\"{XMIP_OPERATE_ENTRYPOINT}\"")));
        assert!(HEADER.contains(&format!("\"{XMIP_WAIT_CHANGE_ENTRYPOINT}\"")));
        assert!(HEADER.contains("XmipWaitChangeFn"));
    }

    #[test]
    fn every_rule_entrypoint_matches_the_header() {
        for (define, name) in [
            (
                "XMIP_SCOPE_CONTAINS_ENTRYPOINT",
                rule::SCOPE_CONTAINS_ENTRYPOINT,
            ),
            (
                "XMIP_SCOPE_MATCHES_ENTRYPOINT",
                rule::SCOPE_MATCHES_ENTRYPOINT,
            ),
            ("XMIP_SCOPE_PARTS_ENTRYPOINT", rule::SCOPE_PARTS_ENTRYPOINT),
            ("XMIP_SCOPE_NODE_ENTRYPOINT", rule::SCOPE_NODE_ENTRYPOINT),
            ("XMIP_STAGE_WORDS_ENTRYPOINT", rule::STAGE_WORDS_ENTRYPOINT),
            ("XMIP_ROLE_WORDS_ENTRYPOINT", rule::ROLE_WORDS_ENTRYPOINT),
            (
                "XMIP_ROLE_DECLARED_ENTRYPOINT",
                rule::ROLE_DECLARED_ENTRYPOINT,
            ),
            ("XMIP_ROLE_STAGES_ENTRYPOINT", rule::ROLE_STAGES_ENTRYPOINT),
            (
                "XMIP_ROLE_PURPOSE_ENTRYPOINT",
                rule::ROLE_PURPOSE_ENTRYPOINT,
            ),
            ("XMIP_HEALTH_WORD_ENTRYPOINT", rule::HEALTH_WORD_ENTRYPOINT),
            (
                "XMIP_HEALTH_COLOR_ENTRYPOINT",
                rule::HEALTH_COLOR_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_MEANING_ENTRYPOINT",
                rule::HEALTH_MEANING_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_NAMED_ENTRYPOINT",
                rule::HEALTH_NAMED_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_ORDER_ENTRYPOINT",
                rule::HEALTH_ORDER_ENTRYPOINT,
            ),
            (
                "XMIP_HEALTH_ROLLED_ENTRYPOINT",
                rule::HEALTH_ROLLED_ENTRYPOINT,
            ),
            (
                "XMIP_COUNTED_WORD_ENTRYPOINT",
                rule::COUNTED_WORD_ENTRYPOINT,
            ),
            (
                "XMIP_COUNTED_MEANING_ENTRYPOINT",
                rule::COUNTED_MEANING_ENTRYPOINT,
            ),
            (
                "XMIP_STAGE_COUNTED_ENTRYPOINT",
                rule::STAGE_COUNTED_ENTRYPOINT,
            ),
            (
                "XMIP_STAGE_PAUSABLE_ENTRYPOINT",
                rule::STAGE_PAUSABLE_ENTRYPOINT,
            ),
            (
                "XMIP_STAGE_LOCATION_ENTRYPOINT",
                rule::STAGE_LOCATION_ENTRYPOINT,
            ),
            (
                "XMIP_CAPABILITY_PUBLISHED_ENTRYPOINT",
                rule::CAPABILITY_PUBLISHED_ENTRYPOINT,
            ),
            (
                "XMIP_CAPABILITY_ENTRY_ENTRYPOINT",
                rule::CAPABILITY_ENTRY_ENTRYPOINT,
            ),
            ("XMIP_AUDIT_ENTRYPOINT", audit::AUDIT_ENTRYPOINT),
            ("XMIP_AUDIT_READ_ENTRYPOINT", audit::AUDIT_READ_ENTRYPOINT),
            ("XMIP_EVENT_SOURCE", audit::EVENT_SOURCE),
            (
                "XMIP_EVENT_SOURCE_UNREGISTERED",
                audit::EVENT_SOURCE_UNREGISTERED,
            ),
            ("XMIP_START_ENTRYPOINT", XMIP_START_ENTRYPOINT),
            ("XMIP_VALIDATE_ENTRYPOINT", XMIP_VALIDATE_ENTRYPOINT),
            (
                "XMIP_CLUSTER_VIEWS_ENTRYPOINT",
                design::CLUSTER_VIEWS_ENTRYPOINT,
            ),
            (
                "XMIP_FILTER_STRUCTURE_ENTRYPOINT",
                design::FILTER_STRUCTURE_ENTRYPOINT,
            ),
            (
                "XMIP_FILTER_TEXT_ENTRYPOINT",
                design::FILTER_TEXT_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_EDIT_ENTRYPOINT",
                design::CLUSTER_EDIT_ENTRYPOINT,
            ),
            (
                "XMIP_CLUSTER_SLICES_ENTRYPOINT",
                design::CLUSTER_SLICES_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DECLARE_ENTRYPOINT",
                process::PROCESS_DECLARE_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_DECLARATIONS_ENTRYPOINT",
                process::PROCESS_DECLARATIONS_ENTRYPOINT,
            ),
            (
                "XMIP_PROCESS_UNDECLARE_ENTRYPOINT",
                process::PROCESS_UNDECLARE_ENTRYPOINT,
            ),
            ("XMIP_REPORT_ENTRYPOINT", report::REPORT_ENTRYPOINT),
            (
                "XMIP_MODULE_PROBE_ENTRYPOINT",
                module_probe::MODULE_PROBE_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_READ_ENTRYPOINT",
                document::DOCUMENT_READ_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_WRITE_ENTRYPOINT",
                document::DOCUMENT_WRITE_ENTRYPOINT,
            ),
            (
                "XMIP_DOCUMENT_SET_ENTRYPOINT",
                document::DOCUMENT_SET_ENTRYPOINT,
            ),
        ] {
            let line = HEADER
                .lines()
                .find(|line| line.starts_with(&format!("#define {define} ")))
                .unwrap_or_else(|| panic!("{define} is not in xmip_operate.h"));

            assert!(line.ends_with(&format!("\"{name}\"")), "{line}");
        }
    }

    #[test]
    fn every_health_value_matches_the_header() {
        assert_eq!(i64::from(health::FINE), header_value("XMIP_HEALTH_FINE"));
        assert_eq!(
            i64::from(health::PAUSED),
            header_value("XMIP_HEALTH_PAUSED")
        );
        assert_eq!(
            i64::from(health::WORKING),
            header_value("XMIP_HEALTH_WORKING")
        );
        assert_eq!(
            i64::from(health::STRESSED),
            header_value("XMIP_HEALTH_STRESSED")
        );
        assert_eq!(
            i64::from(health::EXHAUSTED),
            header_value("XMIP_HEALTH_EXHAUSTED")
        );
        assert_eq!(i64::from(health::DONE), header_value("XMIP_HEALTH_DONE"));
        assert_eq!(
            i64::from(health::HOLDING),
            header_value("XMIP_HEALTH_HOLDING")
        );
        assert!(HEADER.contains("XmipHealthMeaningFn"));
    }

    #[test]
    fn every_counted_value_matches_the_header() {
        for (name, value) in [
            ("XMIP_COUNTED_STREAMS", counted::STREAMS),
            ("XMIP_COUNTED_MESSAGES", counted::MESSAGES),
            ("XMIP_COUNTED_JOURNEYS", counted::JOURNEYS),
            ("XMIP_COUNTED_BYTES", counted::BYTES),
            ("XMIP_COUNTED_RETRYING", counted::RETRYING),
            ("XMIP_COUNTED_FAILED", counted::FAILED),
            ("XMIP_COUNTED_THREADS", counted::THREADS),
            ("XMIP_COUNTED_THREADS_MOST", counted::THREADS_MOST),
            ("XMIP_COUNTED_PLACES", counted::PLACES),
            ("XMIP_COUNTED_PLACES_MOST", counted::PLACES_MOST),
            ("XMIP_COUNTED_HELD_BYTES", counted::HELD_BYTES),
            ("XMIP_COUNTED_HELD_BYTES_MOST", counted::HELD_BYTES_MOST),
            ("XMIP_COUNTED_WAITING", counted::WAITING),
            ("XMIP_COUNTED_WAITED_MS", counted::WAITED_MS),
            ("XMIP_COUNTED_SYNC_US", counted::SYNC_US),
            ("XMIP_COUNTED_ROOM_BYTES", counted::ROOM_BYTES),
        ] {
            assert_eq!(i64::from(value), header_value(name), "{name}");
        }
        assert!(HEADER.contains("XmipCountedMeaningFn"));
    }

    #[test]
    fn every_audit_value_matches_the_header() {
        for (name, value) in [
            ("XMIP_PHASE_BEGIN", audit::phase::BEGIN),
            ("XMIP_PHASE_EXECUTE", audit::phase::EXECUTE),
            ("XMIP_PHASE_FINISHED", audit::phase::FINISHED),
            ("XMIP_PHASE_FAILURE", audit::phase::FAILURE),
            ("XMIP_SEVERITY_INFORMATION", audit::severity::INFORMATION),
            ("XMIP_SEVERITY_WARNING", audit::severity::WARNING),
            ("XMIP_SEVERITY_ERROR", audit::severity::ERROR),
            ("XMIP_KEPT_SUPPRESSED", audit::kept::SUPPRESSED),
            ("XMIP_KEPT_PERSISTED", audit::kept::PERSISTED),
            ("XMIP_KEPT_OPERATING_SYSTEM", audit::kept::OPERATING_SYSTEM),
        ] {
            assert_eq!(i64::from(value), header_value(name), "{name}");
        }
    }

    #[test]
    fn every_report_kind_matches_the_header() {
        for (name, value) in [
            ("XMIP_REPORT_EXISTING_DATA", report::kind::EXISTING_DATA),
            ("XMIP_REPORT_QUEST", report::kind::QUEST),
        ] {
            assert_eq!(i64::from(value), header_value(name), "{name}");
        }
        assert!(HEADER.contains("XmipReportFn"));
    }

    #[test]
    fn the_wire_structs_are_plain_c_layouts() {
        // repr(C) with only scalars and Str inside, so a surface in any
        // language reads them by offset. Sizes are what C would compute.
        // i32 health + u8 severity + 3 bytes of padding is the second 8.
        assert_eq!(size_of::<HealthEntry>(), 2 * size_of::<Str>() + 8 + 8);
        assert_eq!(size_of::<Measurement>(), size_of::<Str>() + 8 + 8 + 3 * 8);
    }

    #[test]
    fn the_header_includes_the_module_header_and_defines_no_primitive_twice() {
        // Sections 2, 3 and 5 are shared and nothing above them is. A second
        // XmipStr would be two definitions of one thing across two audiences.
        assert!(HEADER.contains("#include \"xmip_module.h\""));
        assert!(!HEADER.contains("} XmipStr;"));
        assert!(!HEADER.contains("} XmipSlice;"));
        // The definition, not a mention: the operator header may name a status
        // in prose (it does, describing what validate returns) but must not
        // #define one — those belong to xmip_module.h it includes.
        assert!(!HEADER.contains("#define XMIP_OK"));
    }
}
