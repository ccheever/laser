// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — direct caller records, no timed projection or allocation
use crate::{digest::sha256, extractor, linked, manifest::Manifest};
use lexer_common::{LexOut, Refusal, Token};
use std::{cell::RefCell, mem::MaybeUninit, sync::OnceLock};

// [observed] fragment/bridge.c.in: two 5793-element Level arrays, stride 16.
#[repr(C, align(16))]
struct Scratch([MaybeUninit<u64>; 2 * 5793 * 2]);
#[repr(C, align(16))]
struct Frames([MaybeUninit<u8>; 25904]);
struct Storage {
    scratch: Scratch,
    frames: Frames,
}
impl Storage {
    const fn new() -> Self {
        Self {
            scratch: Scratch([MaybeUninit::uninit(); 2 * 5793 * 2]),
            frames: Frames([MaybeUninit::uninit(); 25904]),
        }
    }
}
thread_local! {
    // Like fragment's adapter: per-thread caller storage, guarded against reentry.
    // No eager clearing: the image must initialize every private byte it reads.
    static STORAGE: RefCell<Storage> = const { RefCell::new(Storage::new()) };
}
struct Ready {
    entry: usize,
    manifest: Manifest,
    literal: Vec<u8>,
}
static READY: OnceLock<Ready> = OnceLock::new();

pub fn exports() -> Result<(Manifest, Vec<u8>), String> {
    let manifest = Manifest::parse(linked::MANIFEST_TEXT)?;
    let literal = manifest.check_literal(linked::LITERAL_TEXT)?;
    Ok((manifest, literal))
}

/// Rechecks file and actual linked mapping before each harness/test session.
pub fn prepare() -> Result<String, String> {
    let (manifest, literal) = exports()?;
    #[cfg(target_os = "macos")]
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    // @ref LLP 0002.003#37-linux-on-arm64 — procfs pins the executable inode even after rename/unlink
    #[cfg(target_os = "linux")]
    let path = std::path::PathBuf::from("/proc/self/exe");
    let file = std::fs::read(&path).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let extracted = extractor::extract(&file, &manifest, &literal)?;
    #[cfg(target_os = "linux")]
    let extracted = crate::elf_extractor::extract_executable(&file, &manifest, &literal)?;
    if extracted.entry_address - extracted.virtual_address != manifest.entry_offset {
        return Err("file entry offset mismatch".into());
    }
    // The generated extern array denotes the entire linked allocation. Borrow
    // that object directly; never extend a slice from a one-byte start symbol.
    let image = unsafe { &linked::IMAGE_START };
    let base = image.as_ptr();
    let size = image.len();
    let entry = extractor::check_loaded_image(
        image,
        std::ptr::addr_of!(linked::IMAGE_END),
        manifest.entry_offset,
        &literal,
    )?;
    // Force first-use TLS setup outside timing (writes remain in the image).
    STORAGE.with_borrow_mut(|s| {
        assert_eq!(s.frames.0.as_mut_ptr() as usize % manifest.frame_align, 0);
        assert_eq!(s.scratch.0.as_mut_ptr() as usize % 8, 0);
    });
    let report = format!("{}; executable={} executableSha256={} imageSha256={} bytes={} entryOffset={} loaded={base:p} called={entry:#x} frozenProgramHash={} relationHash={} machineHash={}",
        if linked::IS_STANDIN {"STANDIN ONLY: NOT THE LEXER; NO THEOREM"} else {"image equality checked; theorem/export provenance must be checked separately"},
        path.display(),sha256(&file),sha256(&literal),size,manifest.entry_offset,
        manifest.frozen_program_hash,manifest.relation_hash,manifest.machine_hash);
    if let Some(previous) = READY.get() {
        if previous.entry != entry
            || previous.literal != literal
            || previous.manifest.entry_offset != manifest.entry_offset
        {
            return Err("loaded artifact changed since preparation".into());
        }
    } else {
        READY
            .set(Ready {
                entry,
                manifest,
                literal,
            })
            .map_err(|_| "concurrent preparation; retry".to_string())?;
    }
    Ok(report)
}

/// # Safety
/// Obey common/CONTRACT.md and call prepare() before testing/timing. Source,
/// outputs and per-thread storage must be disjoint; no recursive entry.
pub unsafe fn lex(
    src: *const u8,
    n: usize,
    tokens: *mut Token,
    capacity: usize,
    refusals: *mut Refusal,
) -> LexOut {
    let ready = READY.get().expect("arm-d prepare() required before lex");
    STORAGE.with_borrow_mut(|s| {
        call(
            ready.entry,
            src,
            n,
            tokens,
            capacity,
            refusals,
            s.scratch.0.as_mut_ptr().cast(),
            s.frames.0.as_mut_ptr().cast(),
        )
    })
}

/// # Safety
/// Entry is a checked ARM64 image obeying the manifest register/host ABI and
/// all contract buffers and frame storage are mapped, aligned and disjoint.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn call(
    entry: usize,
    src: *const u8,
    n: usize,
    tokens: *mut Token,
    capacity: usize,
    refusals: *mut Refusal,
    scratch: *mut u8,
    frames: *mut u8,
) -> LexOut {
    let ntok: usize;
    let nref: usize;
    let consumed: usize;
    // clobber_abi records volatile GPR/SIMD registers and x30; no nomem,
    // readonly or preserves_flags promises. The image must restore host ABI.
    core::arch::asm!("blr x16",
        in("x16") entry,
        inlateout("x0") src => ntok,
        inlateout("x1") n => nref,
        inlateout("x2") tokens => consumed,
        in("x3") capacity,in("x4") refusals,in("x5") scratch,in("x6") frames,
        clobber_abi("C"),
    );
    LexOut {
        ntok,
        nref,
        consumed,
    }
}
