// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — test packaging independently of any lexer theorem
use crate::{adapter, digest::sha256, extractor, linked, manifest::Manifest, writer};
use lexer_common::{LexOut, Padded, Refusal, Token};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

const STANDIN_JSON: &str = include_str!("../image/standin/lexer-image.json");
const STANDIN_WORDS: &str = include_str!("../image/standin/lexer-image.words");
fn fixture() -> (Manifest, Vec<u8>) {
    let m = Manifest::parse(STANDIN_JSON).unwrap();
    let words = m.check_literal(STANDIN_WORDS).unwrap();
    (m, words)
}
fn put32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn put64(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_le_bytes());
}
fn get32(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "laser-arm-d-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn tool(c: &mut Command) {
    let out = c.output().unwrap();
    assert!(
        out.status.success(),
        "{c:?}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn digest_known_vectors() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn independent_export_and_contract_rejections() {
    let (m, _) = fixture();
    for (a, b) in [
        ("entryOffset 0", "entryOffset 4"),
        ("pool standin 16 5", "pool standin 17 5"),
        ("0x00000042", "0x01000042"),
        ("frameBytes 25904", "frameBytes 25920"),
        ("codeBitmap 1 1 1 1 0 0", "codeBitmap 1 1 1 0 1 0"),
    ] {
        assert!(
            m.check_literal(&STANDIN_WORDS.replace(a, b)).is_err(),
            "{a}"
        );
    }
    for (a, b) in [
        ("\"frameBytes\": 25904", "\"frameBytes\": 0"),
        ("\"entryOffset\": 0", "\"entryOffset\": 16"),
        ("\"offset\": 16", "\"offset\": 4"),
        ("0xaa0103e2", "0xaa0103e3"),
        ("x0=ntok x1=nref x2=consumed", "x0=consumed x1=ntok x2=nref"),
    ] {
        assert!(Manifest::parse(&STANDIN_JSON.replace(a, b)).is_err(), "{a}");
    }
    assert!(Manifest::parse(&STANDIN_JSON.replacen('{', "{\"format\":\"duplicate\",", 1)).is_err());
    assert!(Manifest::parse(&(STANDIN_JSON.to_owned() + "false")).is_err());
}

#[test]
fn writer_link_extract_both_dyld_formats() {
    let (m, literal) = fixture();
    let temp = Temp::new();
    let object = temp.0.join("image.o");
    fs::write(&object, writer::object(&m).unwrap()).unwrap();
    let source = temp.0.join("main.c");
    fs::write(&source,"extern const unsigned char laser_lex_spans_d[], laser_lex_spans_d_end[];\nint main(void) { return laser_lex_spans_d_end - laser_lex_spans_d != 24; }\n").unwrap();
    for flag in ["-Wl,-no_fixup_chains", "-Wl,-fixup_chains"] {
        let exe = temp.0.join(if flag.contains("no_") {
            "legacy"
        } else {
            "chains"
        });
        tool(
            Command::new("clang")
                .args(["-arch", "arm64", "-mmacosx-version-min=13.0", flag])
                .arg(&source)
                .arg(&object)
                .arg("-o")
                .arg(&exe),
        );
        tool(&mut Command::new(&exe));
        let data = fs::read(&exe).unwrap();
        let got = extractor::extract(&data, &m, &literal).unwrap();
        assert_eq!(got.bytes, literal);
        assert_eq!(got.entry_address, got.virtual_address);
        for at in got.file_range.clone() {
            let mut changed = data.clone();
            changed[at] ^= 0x80;
            assert!(extractor::extract(&changed, &m, &literal)
                .unwrap_err_string()
                .contains("image byte"));
        }
    }
}

// Keep error assertions usable without giving extracted image data a Debug API.
trait ErrorString {
    fn unwrap_err_string(self) -> String;
}
impl<T> ErrorString for Result<T, String> {
    fn unwrap_err_string(self) -> String {
        match self {
            Err(e) => e,
            Ok(_) => panic!("unexpected acceptance"),
        }
    }
}

#[test]
fn object_bounds_symbols_and_every_byte() {
    let (m, literal) = fixture();
    let object = writer::object(&m).unwrap();
    let got = extractor::extract(&object, &m, &literal).unwrap();
    assert_eq!(got.bytes, literal);
    for end in 0..object.len() {
        assert!(
            extractor::extract(&object[..end], &m, &literal).is_err(),
            "accepted truncation at {end}"
        );
    }
    for at in got.file_range {
        let mut changed = object.clone();
        changed[at] ^= 1;
        assert!(extractor::extract(&changed, &m, &literal).is_err());
    }
    for (offset, value) in [
        (16, u32::MAX),
        (20, u32::MAX),
        (36, 7),
        (152, u32::MAX),
        (192, u32::MAX),
        (196, u32::MAX),
        (200, u32::MAX),
        (204, u32::MAX),
    ] {
        let mut changed = object.clone();
        put32(&mut changed, offset, value);
        assert!(
            extractor::extract(&changed, &m, &literal).is_err(),
            "accepted malformed offset {offset}"
        );
    }
    let mut changed = object.clone();
    put64(&mut changed, 136, u64::MAX);
    assert!(extractor::extract(&changed, &m, &literal).is_err());
    let sym = get32(&object, 192);
    let mut changed = object.clone();
    put64(&mut changed, sym + 24, 20);
    assert!(extractor::extract(&changed, &m, &literal).is_err());
    let mut changed = object.clone();
    changed[sym + 5] = 2;
    assert!(extractor::extract(&changed, &m, &literal).is_err());
    let mut changed = object.clone();
    let reloc = changed.len();
    changed.extend_from_slice(&[0; 8]);
    put32(&mut changed, 164, 1);
    put32(&mut changed, 160, reloc as u32);
    assert!(extractor::extract(&changed, &m, &literal)
        .unwrap_err_string()
        .contains("relocations"));
}

// A third command added to the known stand-in object, with section/symtab file
// offsets moved accordingly. This fixture is intentionally outside writer.rs.
fn dyld_object(stream: &[u8], field: usize) -> Vec<u8> {
    let (m, _) = fixture();
    let original = writer::object(&m).unwrap();
    let mut data = original[..208].to_vec();
    data.extend_from_slice(&[0; 48]);
    data.extend_from_slice(&original[208..]);
    put32(&mut data, 16, 3);
    put32(&mut data, 20, 224);
    put64(&mut data, 72, 256);
    put32(&mut data, 152, 256);
    put32(&mut data, 192, get32(&original, 192) as u32 + 48);
    put32(&mut data, 200, get32(&original, 200) as u32 + 48);
    put32(&mut data, 208, 0x80000022);
    put32(&mut data, 212, 48);
    let start = data.len();
    data.extend_from_slice(stream);
    put32(&mut data, 208 + field, start as u32);
    put32(&mut data, 212 + field, stream.len() as u32);
    data
}

#[test]
fn legacy_fixups_in_code_or_pool_fail_closed() {
    let (m, literal) = fixture();
    for offset in [0, 16, 20] {
        let rebase = dyld_object(&[0x12, 0x20, offset, 0x51, 0], 8);
        let error = extractor::extract(&rebase, &m, &literal).unwrap_err_string();
        assert!(error.contains("fixup in image segment"), "{error}");
        for field in [16, 24, 32] {
            let bind = dyld_object(&[0x70, offset, 0x90, 0], field);
            let error = extractor::extract(&bind, &m, &literal).unwrap_err_string();
            assert!(
                error.contains("fixup in image segment") || error.contains("outside segment"),
                "{error}"
            );
        }
    }
    for stream in [
        &[0x20, 0x80][..],
        &[0xd0, 0][..],
        &[
            0x70, 0, 0xc0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        ][..],
    ] {
        assert!(extractor::extract(&dyld_object(stream, 16), &m, &literal).is_err());
    }
}

fn chained_executable(start: u16) -> Vec<u8> {
    let (m, _) = fixture();
    let original = writer::object(&m).unwrap();
    let mut data = original[..208].to_vec();
    data.extend_from_slice(&[0; 16]);
    data.extend_from_slice(&original[208..]);
    put32(&mut data, 12, 2);
    put32(&mut data, 16, 3);
    put32(&mut data, 20, 192);
    data[40..46].copy_from_slice(b"__TEXT");
    put64(&mut data, 56, 0x100000000);
    put64(&mut data, 72, 0);
    put64(&mut data, 136, 0x100000000 + 224);
    put32(&mut data, 152, 224);
    let symbols = get32(&original, 192) + 16;
    put32(&mut data, 192, symbols as u32);
    put32(&mut data, 200, get32(&original, 200) as u32 + 16);
    put64(&mut data, symbols + 8, 0x100000000 + 224);
    put64(&mut data, symbols + 24, 0x100000000 + 248);
    put32(&mut data, 208, 0x80000034);
    put32(&mut data, 212, 16);
    let payload = data.len();
    put32(&mut data, 216, payload as u32);
    put32(&mut data, 220, 60);
    data.extend_from_slice(&[0; 60]);
    put32(&mut data, payload + 4, 28);
    put32(&mut data, payload + 28, 1);
    put32(&mut data, payload + 32, 8);
    put32(&mut data, payload + 36, 24);
    data[payload + 40..payload + 42].copy_from_slice(&16384u16.to_le_bytes());
    data[payload + 42..payload + 44].copy_from_slice(&2u16.to_le_bytes());
    data[payload + 56..payload + 58].copy_from_slice(&1u16.to_le_bytes());
    data[payload + 58..payload + 60].copy_from_slice(&start.to_le_bytes());
    let size = data.len() as u64;
    put64(&mut data, 64, size);
    put64(&mut data, 80, size);
    data
}

#[test]
fn chained_fixups_and_malformed_metadata_fail_closed() {
    let (m, literal) = fixture();
    let clean = chained_executable(0xffff);
    extractor::extract(&clean, &m, &literal).unwrap();
    for start in [224, 240, 244, 0x8000] {
        let error =
            extractor::extract(&chained_executable(start), &m, &literal).unwrap_err_string();
        assert!(error.contains("fixup chain in image segment"), "{error}");
    }
    let p = get32(&clean, 216);
    for (field, value) in [(0, 1), (4, u32::MAX), (28, 2), (32, u32::MAX), (36, 1)] {
        let mut bad = clean.clone();
        put32(&mut bad, p + field, value);
        assert!(extractor::extract(&bad, &m, &literal).is_err());
    }
    let mut bad = clean.clone();
    put64(&mut bad, p + 44, 4);
    assert!(extractor::extract(&bad, &m, &literal).is_err());
}

#[test]
fn malformed_byte_mutations_never_panic() {
    let (m, literal) = fixture();
    for original in [writer::object(&m).unwrap(), chained_executable(0xffff)] {
        for at in 0..original.len() {
            for value in [0, 0xff] {
                let mut bad = original.clone();
                bad[at] = value;
                let checked = std::panic::catch_unwind(|| extractor::extract(&bad, &m, &literal));
                assert!(checked.is_ok(), "reader panic at {at}={value}");
                if let Ok(Ok(image)) = checked {
                    assert_eq!(image.bytes, literal);
                }
            }
        }
    }
}

#[test]
fn current_executable_and_loaded_mapping() {
    adapter::prepare().unwrap();
    let (m, literal) = adapter::exports().unwrap();
    let file = fs::read(std::env::current_exe().unwrap()).unwrap();
    let got = extractor::extract(&file, &m, &literal).unwrap();
    assert_eq!(got.bytes, literal);
    let base = std::ptr::addr_of!(linked::IMAGE_START);
    let extent = std::ptr::addr_of!(linked::IMAGE_END) as usize - base as usize;
    let entry = unsafe { extractor::check_loaded(base, extent, m.entry_offset, &literal) }.unwrap();
    assert_eq!(entry, base as usize + m.entry_offset);
    if linked::IS_STANDIN {
        let src = Padded::new(b"abc\n");
        let mut toks = [Token::default(); 9];
        let mut refs = [Refusal::default(); 20];
        for _ in 0..3 {
            assert_eq!(
                unsafe {
                    adapter::lex(
                        src.as_ptr(),
                        src.len(),
                        toks.as_mut_ptr(),
                        toks.len(),
                        refs.as_mut_ptr(),
                    )
                },
                LexOut {
                    ntok: 0,
                    nref: 0,
                    consumed: 4
                }
            );
        }
    }
}

#[test]
fn loaded_executable_copy_calls_checked_address_and_detects_every_flip() {
    use std::ffi::c_void;
    extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        fn sys_icache_invalidate(addr: *mut c_void, len: usize);
    }
    let (m, literal) = fixture();
    unsafe {
        // A private copy avoids trying to modify signed __TEXT pages. The same
        // loaded checker verifies this exact address immediately before its call.
        let map = mmap(std::ptr::null_mut(), 16384, 3, 0x1002, -1, 0);
        assert_ne!(
            map as isize,
            -1,
            "mmap: {}",
            std::io::Error::last_os_error()
        );
        let base = map.cast::<u8>();
        let source = if linked::IS_STANDIN {
            let loaded = std::ptr::addr_of!(linked::IMAGE_START);
            extractor::check_loaded(loaded, literal.len(), m.entry_offset, &literal).unwrap();
            loaded
        } else {
            literal.as_ptr()
        };
        std::ptr::copy_nonoverlapping(source, base, literal.len());
        sys_icache_invalidate(map, literal.len());
        assert_eq!(
            mprotect(map, 16384, 5),
            0,
            "mprotect RX: {}",
            std::io::Error::last_os_error()
        );
        let entry = extractor::check_loaded(base, literal.len(), m.entry_offset, &literal).unwrap();
        assert_eq!(entry, base as usize);
        let src = Padded::new(b"hello");
        let mut toks = [Token::default(); 11];
        let mut refs = [Refusal::default(); 20];
        let mut scratch = vec![0u64; 2 * 5793 * 2];
        let mut frames = vec![0u128; 25904 / 16];
        assert_eq!(
            adapter::call(
                entry,
                src.as_ptr(),
                src.len(),
                toks.as_mut_ptr(),
                toks.len(),
                refs.as_mut_ptr(),
                scratch.as_mut_ptr().cast(),
                frames.as_mut_ptr().cast()
            ),
            LexOut {
                ntok: 0,
                nref: 0,
                consumed: 5
            }
        );
        assert_eq!(mprotect(map, 16384, 3), 0);
        for at in 0..literal.len() {
            *base.add(at) ^= 1;
            assert!(
                extractor::check_loaded(base, literal.len(), m.entry_offset, &literal).is_err(),
                "accepted loaded flip {at}"
            );
            *base.add(at) ^= 1;
        }
        assert!(extractor::check_loaded(base, literal.len() - 1, 0, &literal).is_err());
        assert!(extractor::check_loaded(base, literal.len(), literal.len(), &literal).is_err());
        assert_eq!(munmap(map, 16384), 0);
    }
}

#[test]
fn nonzero_entry_and_explicit_bitmap_round_trip() {
    let (mut m, _) = fixture();
    m.entry_offset = 4;
    let literal = m.bytes();
    let got = extractor::extract(&writer::object(&m).unwrap(), &m, &literal).unwrap();
    assert_eq!(got.entry_address - got.virtual_address, 4);
    let text = STANDIN_JSON.replace(
        "\"codeWords\": 4,",
        "\"codeWords\": 4,\n\"codeBitmap\": [true,true,true,true,false,false],",
    );
    assert_eq!(Manifest::parse(&text).unwrap().code_bitmap, m.code_bitmap);
}
