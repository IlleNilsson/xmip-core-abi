//! The wire form of the boundary: `#[repr(C)]` mirrors of `include/xmip_module.h`.
//!
//! ADR-0012 clause 1: the header is normative and this is not. Every layout,
//! name and number below follows the header, less the `Xmip` prefix where the
//! crate already supplies it — and where the two ever disagree, the header is
//! right and this is a defect. `ffi` because that is the recognized standard
//! name for exactly this layer, the same rule ADR-0011 applies to protocol
//! names.
//!
//! Declarations only. Nothing here dereferences a pointer, so nothing here is
//! `unsafe` — the crate's `deny(unsafe_code)` stands untouched. The one place
//! that legitimately crosses the boundary in this repository is the
//! conformance fixture in `examples/`, which lowers the lint at the top of the
//! file with its reason, exactly as the manifest comment says the vtable will.

/// Header section 3. `i32`, because that is what crosses the boundary.
pub mod status {
    pub const OK: i32 = 0;

    // Caller error. The call was wrong; repeating it unchanged will fail again.
    pub const INVALID: i32 = -1;
    pub const UNSUPPORTED: i32 = -2;
    pub const STATE: i32 = -3;
    pub const NOT_FOUND: i32 = -4;

    // Data. The input is at fault, not the caller and not the environment.
    pub const MALFORMED: i32 = -10;
    pub const CONTRACT: i32 = -11;
    pub const TRUNCATED: i32 = -12;

    // Environment.
    pub const IO: i32 = -20;
    pub const TIMEOUT: i32 = -21;
    pub const UNAVAILABLE: i32 = -22;
    pub const AUTH: i32 = -23;
    pub const CAPACITY: i32 = -24;

    // Control.
    pub const CANCELLED: i32 = -30;
    pub const AGAIN: i32 = -31;

    // Terminal. The module instance is unusable and must be destroyed.
    pub const INTERNAL: i32 = -40;
    pub const PANIC: i32 = -41;

    /// `XMIP_IS_RETRYABLE`. A property of the code, not of the call site.
    #[must_use]
    pub const fn is_retryable(code: i32) -> bool {
        matches!(code, TIMEOUT | UNAVAILABLE | CAPACITY | AGAIN)
    }

    /// `XMIP_IS_TERMINAL`. The instance is finished and must be destroyed.
    #[must_use]
    pub const fn is_terminal(code: i32) -> bool {
        matches!(code, INTERNAL | PANIC)
    }
}

/// A borrowed byte range. Header section 2: never owned by the receiver,
/// never null-terminated, valid only for the duration of the call it was
/// passed to. `ptr` may be null only when `len` is 0.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slice {
    pub ptr: *const u8,
    pub len: usize,
}

/// A borrowed UTF-8 string; a [`Slice`] whose producer guarantees valid
/// UTF-8. `typedef XmipSlice XmipStr` in the header, a distinct type here
/// because Rust can afford the distinction the typedef could not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Str {
    pub ptr: *const u8,
    pub len: usize,
}

impl Str {
    /// A borrow of a `'static` string — the one case where the "valid only
    /// for the call" rule is satisfied trivially, and the case a descriptor's
    /// names are expected to be.
    #[must_use]
    pub const fn from_static(text: &'static str) -> Self {
        Self {
            ptr: text.as_ptr(),
            len: text.len(),
        }
    }

    /// The empty string, which the header permits as `{ NULL, 0 }`.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            ptr: core::ptr::null(),
            len: 0,
        }
    }
}

/// Header section 4: what the module says it is, in wire form. The idiomatic
/// form is [`crate::descriptor::ModuleDescriptor`]; this is the one that
/// crosses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireDescriptor {
    pub abi_version: u32,
    pub provider: Str,
    pub module: Str,
    pub standard: Str,
    pub trait_major: u32,
    pub trait_minor: u32,
    pub module_major: u32,
    pub module_minor: u32,
    pub module_patch: u32,
}

/// Header section 6: what a module may call back into. Deliberately small —
/// no allocator, no thread pool, no clock, no configuration store.
#[repr(C)]
pub struct Host {
    pub abi_version: u32,
    pub ctx: *mut core::ffi::c_void,
    pub log: Option<
        unsafe extern "C" fn(ctx: *mut core::ffi::c_void, level: i32, target: Str, message: Str),
    >,
    pub cancelled: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void) -> i32>,
    pub journey_id: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void) -> Str>,
}

/// Header section 7: the module handle the entrypoint fills.
#[repr(C)]
pub struct Module {
    pub descriptor: WireDescriptor,
    pub state: *mut core::ffi::c_void,
    pub vtable: *const core::ffi::c_void,
    pub last_error: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> Str>,
    pub destroy: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void)>,
}

/// `XmipCreateModuleFn`: the one exported symbol's signature, named
/// [`crate::XMIP_ENTRYPOINT`].
pub type CreateModuleFn = unsafe extern "C" fn(host: *const Host, out: *mut Module) -> i32;

/// An owned byte buffer crossing the boundary. Header section 2:
/// released by calling the function it carries — never `free()`, never the
/// receiver's allocator, because no allocator is shared across the boundary
/// (specification section 4, the rule with no exceptions).
#[repr(C)]
pub struct Buffer {
    pub ptr: *mut u8,
    pub len: usize,
    pub owner: *mut core::ffi::c_void,
    pub release:
        Option<unsafe extern "C" fn(owner: *mut core::ffi::c_void, ptr: *mut u8, len: usize)>,
}

/// Pull source; header section 5. Streams may be larger than memory, so a
/// stream never crosses as a buffer. `read` returns bytes written, 0 at end
/// of stream, or a negative status — and a short read is not end of stream.
#[repr(C)]
pub struct Reader {
    pub ctx: *mut core::ffi::c_void,
    pub read:
        Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void, buf: *mut u8, len: usize) -> i64>,
}

/// Push sink; header section 5. A partial write is legal and the caller
/// re-offers the remainder. `finish` is called exactly once, including on the
/// failure path, with the outcome so far — so a sink can tell a completed
/// stream from an abandoned one.
#[repr(C)]
pub struct Writer {
    pub ctx: *mut core::ffi::c_void,
    pub write: Option<
        unsafe extern "C" fn(ctx: *mut core::ffi::c_void, buf: *const u8, len: usize) -> i64,
    >,
    pub finish: Option<unsafe extern "C" fn(ctx: *mut core::ffi::c_void, outcome: i32) -> i32>,
}

/// Every trait table begins with this; header section 8. `trait_major` and
/// `trait_minor` repeat the descriptor's, and a table that states another
/// version is refused before anything on it is called. `configure` runs
/// once before `start`; `start` and `stop` may repeat in that order; calls on
/// the trait itself are legal only between them, for every trait, a unit's
/// included. Conformance rule 7: a module tolerates `stop` without `start`
/// and unknown keys in the TOML fragment, because a host crashing during
/// recovery calls these in orders no happy path produces.
#[repr(C)]
pub struct VtableHeader {
    pub trait_major: u32,
    pub trait_minor: u32,
    pub configure: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, toml: Str) -> i32>,
    pub start: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> i32>,
    pub stop: Option<unsafe extern "C" fn(state: *mut core::ffi::c_void) -> i32>,
}

/// `XMIP_DIR_RECEIVE` / `XMIP_DIR_SEND`; header section 9. One module may
/// declare both — ADR-0010's direction neutrality, which retired a split that
/// once said everything twice across 44 repositories.
pub const DIR_RECEIVE: u32 = 1;
pub const DIR_SEND: u32 = 2;

/// Where a receiving transport hands a stream to the host; header section 9.
/// The one place the boundary is concurrent in the module-to-host direction:
/// the module calls `deliver` on threads of its own choosing, and the host's
/// sink is thread-safe (specification section 5). `reply` is null when the
/// transport has no reply channel — a fact about the protocol, never about
/// the artifact.
#[repr(C)]
pub struct DeliverySink {
    pub ctx: *mut core::ffi::c_void,
    pub deliver: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            body: *const Reader,
            peer: Str,
            reply: *const Writer,
        ) -> i32,
    >,
}

/// The transport trait table; header section 9. Receiving is push — the host
/// installs the sink after `configure` and before `start`, and the module
/// delivers when a stream arrives. Sending is pull. A module that declares
/// one direction answers `UNSUPPORTED` from the other.
#[repr(C)]
pub struct TransportVtable {
    pub header: VtableHeader,
    pub directions: u32,
    pub set_sink: Option<
        unsafe extern "C" fn(state: *mut core::ffi::c_void, sink: *const DeliverySink) -> i32,
    >,
    pub send: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            body: *const Reader,
            reply: *const Writer,
        ) -> i32,
    >,
}

/// One thing the module has to say about a stream; header section 3. Borrowed
/// from the module and valid until the next call on the same instance.
/// `offset` is `u64::MAX` when the diagnostic has no byte position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diagnostic {
    pub code: i32,
    pub message: Str,
    pub location: Str,
    pub offset: u64,
}

/// The contract trait table; header section 12. `load` interprets the
/// descriptor in the standard's own terms — a schema document, a pattern, a
/// message type — and hands back an opaque contract; `validate` judges a
/// stream against it, `OK` with `out_len` 0 when the stream holds; `implies`
/// answers what the contract already determines about a key, or `NOT_FOUND`.
/// The Rust technologies under `xmip-core-contract` implement the same shape
/// through the `Contract` trait; this is the form a module in any other
/// language presents (ADR-0042 decision 3).
#[repr(C)]
pub struct ContractVtable {
    pub header: VtableHeader,
    pub load: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            descriptor: Str,
            out_contract: *mut *mut core::ffi::c_void,
        ) -> i32,
    >,
    pub release: Option<
        unsafe extern "C" fn(state: *mut core::ffi::c_void, contract: *mut core::ffi::c_void),
    >,
    pub validate: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            contract: *mut core::ffi::c_void,
            input: *const Reader,
            out: *mut *const Diagnostic,
            out_len: *mut usize,
        ) -> i32,
    >,
    pub implies: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            contract: *mut core::ffi::c_void,
            key: Str,
            out: *mut Str,
        ) -> i32,
    >,
}

/// Header section 13: a Work Process unit, advanced one turn at a time.
/// `declared` borrows what the unit declares until `destroy`; `advance`
/// writes a turn's answer into the host's buffer, or answers `CAPACITY`
/// with the bytes it needs in `out_len`. The module keeps nothing between
/// turns, so between `start` and `stop` `advance` is called from any thread,
/// many at once.
#[repr(C)]
pub struct WorkProcessVtable {
    pub header: VtableHeader,
    pub declared:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, out: *mut Slice) -> i32>,
    pub advance: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            turn: Slice,
            out: *mut u8,
            cap: usize,
            out_len: *mut usize,
        ) -> i32,
    >,
}

/// `XmipValueKind`; header section 10. A C enum, so an `i32` on the wire.
pub mod value_kind {
    pub const NULL: i32 = 0;
    pub const BOOL: i32 = 1;
    pub const NUMBER: i32 = 2;
    pub const STRING: i32 = 3;
    pub const BINARY: i32 = 4;
    pub const SEQUENCE: i32 = 5;
    pub const MAP: i32 = 6;
}

/// Where a Promote unit hands each value it promotes; header section 14.
/// What `promoted` is handed is borrowed for that call.
#[repr(C)]
pub struct PromotionSink {
    pub ctx: *mut core::ffi::c_void,
    pub promoted: Option<
        unsafe extern "C" fn(
            ctx: *mut core::ffi::c_void,
            property: Str,
            kind: i32,
            value: Slice,
        ) -> i32,
    >,
}

/// Header section 14: a Promote unit. `open` takes a step entry's stage word
/// and its settings as one JSON object and gives back the step, once per
/// entry; `promote` reads a Message's content and hands each value found to
/// the sink, from any thread, many at once; `release` lets a step go.
#[repr(C)]
pub struct PromoteVtable {
    pub header: VtableHeader,
    pub open: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            stage: Str,
            settings: Str,
            out_step: *mut *mut core::ffi::c_void,
        ) -> i32,
    >,
    pub release:
        Option<unsafe extern "C" fn(state: *mut core::ffi::c_void, step: *mut core::ffi::c_void)>,
    pub promote: Option<
        unsafe extern "C" fn(
            state: *mut core::ffi::c_void,
            step: *mut core::ffi::c_void,
            content: *const Reader,
            sink: *const PromotionSink,
        ) -> i32,
    >,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_promote_table_is_the_headers_shape() {
        let pointer = core::mem::size_of::<usize>();
        assert_eq!(
            core::mem::size_of::<PromoteVtable>(),
            core::mem::size_of::<VtableHeader>() + 3 * pointer
        );
        assert_eq!(core::mem::size_of::<PromotionSink>(), 2 * pointer);
        assert_eq!(value_kind::BINARY, 4);
    }

    #[test]
    fn the_work_process_table_is_the_headers_shape() {
        let pointer = core::mem::size_of::<usize>();
        assert_eq!(
            core::mem::size_of::<WorkProcessVtable>(),
            core::mem::size_of::<VtableHeader>() + 2 * pointer
        );
    }

    #[test]
    fn the_contract_table_is_the_headers_shape() {
        // Five words of header, then four function pointers, on the wire.
        let pointer = core::mem::size_of::<usize>();
        assert_eq!(
            core::mem::size_of::<ContractVtable>(),
            core::mem::size_of::<VtableHeader>() + 4 * pointer
        );
        assert_eq!(core::mem::size_of::<Diagnostic>(), 8 + 2 * 2 * pointer + 8);
    }

    #[test]
    fn the_status_numbers_are_the_headers_numbers() {
        // Spot-checked against the #defines rather than restated wholesale;
        // the grouping is what matters and the endpoints prove the groups.
        assert_eq!(status::OK, 0);
        assert_eq!(status::UNSUPPORTED, -2);
        assert_eq!(status::MALFORMED, -10);
        assert_eq!(status::CAPACITY, -24);
        assert_eq!(status::PANIC, -41);
    }

    #[test]
    fn retryable_matches_the_header_macro() {
        assert!(status::is_retryable(status::TIMEOUT));
        assert!(status::is_retryable(status::AGAIN));
        assert!(
            !status::is_retryable(status::IO),
            "IO faults repeat; the header says so"
        );
        assert!(!status::is_retryable(status::PANIC));
    }

    #[test]
    fn a_static_str_borrows_correctly() {
        let s = Str::from_static("core");

        assert_eq!(s.len, 4);
        assert!(!s.ptr.is_null());
        assert!(Str::empty().ptr.is_null());
    }
}
