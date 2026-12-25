//! Module with keywords and metadata related to LLVM.

/// The linkage types for global variables and functions.
/// <https://llvm.org/docs/LangRef.html#linkage-types>
#[allow(dead_code)]
pub enum Linkage {
    Private,
    Internal,
    AvailableExternally,
    LinkOnce,
    Weak,
    Appending,
    ExternWeak,
    LinkOnceODR,
    WeakODR,
    External
}

#[allow(dead_code)]
pub enum CallingConvention {
    CCC,
    FastCC,
    ColdCC,
    GHCCC,
    HiPECC,
    AnyRegCC,
    PreserveMostCC,
    PreserveAllCC,
    PreserveNoneCC,
    CXXFastTLSCC,
    TailCC,
    SwiftCC,
    SwiftTailCC,
    CFGuardCheckCC,
    CC(u32)
}

#[allow(dead_code)]
pub enum VisibilityStyle{
    Default,
    Hidden,
    Protected
}

#[allow(dead_code)]
pub enum DLLStorageClass {
    DLLImport,
    DLLExport
}

pub enum AllocKind {
    Alloc,
    Realloc,
    Free,
    Uninitialized,
    Zeroed,
    Aligned
}

pub enum FramePointer {
    /// Default
    None,
    Reserved,
    NonLeaf,
    All
}

pub enum UWTable {
    Sync,
    Async
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModRef {
    None,
    Read,
    Write,
    ReadWrite,
}

/// Access effects for LLVM's `memory(...)` function attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryEffects {
    pub default: ModRef,
    pub argmem: ModRef,
    pub inaccessiblemem: ModRef,
}

pub enum FunctionAttribute {
    AlignStack(u64),
    AlignLoops(u64),
    AllocFamily(String),
    /// LLVM allows a comma-separated set of flags, e.g. `allockind("alloc,zeroed,aligned")`.
    AllocKind(Vec<AllocKind>),
    AllocSize { elem_size: u32, num_elems: Option<u32> },
    AlwaysInline,
    Builtin,
    Cold,
    Convergent,
    DisableSanitizerInstrumentation,
    DontCallError,
    DontCallWarn,
    FnRetThunkReturn,
    FramePointer(FramePointer),
    Hot,
    HybridPatchable,
    InlineHint,
    JumpTable,
    LikelyModuleLocal,
    LinkerOutputSection,
    Memory(MemoryEffects),
    Minsize,
    Naked,
    NoInlineLineTables(bool),
    NoBuiltin,
    NoCallback,
    NoDivergenceSource,
    AlwaysUniform,
    NoDuplicate,
    NoFree,
    NoImplicitFloat,
    NoInline,
    NoIPA,
    NoMerge,
    NonLazyBind,
    NoProfile,
    SkipProfile,
    NoRedzone,
    NoReturn,
    NoRecurse,
    WillReturn,
    NoSync,
    NoUnwind,
    NoSanitizeBounds,
    NullPointerIsValid,
    OptDebug,
    OptForFuzzing,
    OptNone,
    OptSize,
    ReturnsTwice,
    SafeStack,
    SanitizeAddress,
    SanitizeMemory,
    SanitizeThread,
    SanitizeConcurrency,
    SanitizeHWAddress,
    SanitizeMemtag,
    SanitizeRealtime,
    SanitizeAllocToken,
    SpeculativeLoadHardening,
    Speculatable,
    SSP,
    SSPStrong,
    SSPReq,
    StrictFP,
    DenormalFPEnv,
    UWTable(UWTable),
    NOCFCheck,
    ShadowCallStack,
    MustProgress,
    /// `vscale_range(min[, max])` with `1 <= min <= max`; shorthand `vscale_range(n)` sets both to `n`.
    VScaleRange { min: u32, max: u32 },
    NoOutline,
    NoCreateUndefOrPoison,
    /// Generic LLVM string attributes (`"key"` or `"key"="value"`), covering e.g.
    /// `"alloc-variant-zeroed"`, `"indirect-tls-seg-refs"`, `"patchable-function*"`,
    /// `"tail-pad-*"`, `"probe-stack"`, `"stack-probe-size"`, `"no-stack-arg-probe"`,
    /// `"oracle-function"`, `"thunk"`, `"warn-stack-size"`, `"unsafe-stack-size"`,
    /// and `"modular-format"`.
    StringAttr { key: String, value: Option<String> },
}

/// TODO: Make the CallSiteAttributes fields contain useful information.
pub enum CallSiteAttributes {
    VectorFunctionABIVariant,
    Preallocated
}

pub enum GlobalAttributes {
    NoSanitizeAddress,
    NoSanitizeHWAddress,
    SanitizeMemtag,
    SanitizeAddressDynInit
}

pub enum FastMathFlags {
    Fast,
    NNaN,
    NInf,
    NSZ
}
