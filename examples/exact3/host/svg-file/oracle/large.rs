// A sparse temporary file supplies an actual slice crossing 2^32 on both
// audit hosts. The zero-filled hole is inside a comment, never a String
// payload. The bytes after it must still affect the lowered result.
fn large_document() {
    use std::{
        ffi::c_void,
        fs::File,
        io::{Seek, SeekFrom, Write},
        os::fd::AsRawFd,
    };
    unsafe extern "C" {
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
    }
    let file = std::path::PathBuf::from(std::env::var_os("TMPDIR").unwrap()).join("wide-input.svg");
    let mut f = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&file)
        .unwrap();
    std::fs::remove_file(file).unwrap();
    f.write_all(b"<svg width='19'><!--").unwrap();
    f.seek(SeekFrom::Start(1u64 << 32)).unwrap();
    f.write_all(b"-->\n<text font-size='0px'>beyond</text></svg>")
        .unwrap();
    let n = usize::try_from(f.metadata().unwrap().len()).unwrap();
    // POSIX PROT_READ and MAP_PRIVATE. The unlinked file has one writer,
    // already finished. Neither parser can retain the mapping.
    unsafe {
        let p = mmap(std::ptr::null_mut(), n, 1, 2, f.as_raw_fd(), 0);
        assert_ne!(p as isize, -1);
        let s = std::str::from_utf8(std::slice::from_raw_parts(p.cast::<u8>(), n)).unwrap();
        assert_eq!(sniff(s.as_bytes()), port::sniff(s.as_bytes()));
        assert_eq!(
            format!("{:?}", natural(s.as_bytes())),
            format!("{:?}", port::natural(s.as_bytes()))
        );
        assert_eq!(xml::root_tag(s), port::xml::root_tag(s));
        let a = parse(s).unwrap();
        let b = port::parse(s).unwrap();
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        assert!(format!("{a:?}").contains("beyond"));
        assert_eq!(munmap(p, n), 0);
    }
    println!("paged {n}");
}

fn large_text() {
    // Split a multibyte scalar, an entity, a CDATA delimiter and a comment
    // across pages. Retain the payload after both decoded and literal '&'.
    let a = "x".repeat(16 * 1024 * 1024 - 2);
    // A cut inside a scalar makes sniff read the whole valid prefix.
    // It stops a processing instruction at '>', while XML needs '?>'.
    let start = format!("<!--{}é", "a".repeat(4091));
    for tail in [
        format!(" {}-->", "é".repeat(3250)),
        format!("--> <?{}>", "b".repeat(7000)),
        format!("--> <?{}?>", "b".repeat(7000)),
    ] {
        let head = format!("{start}{tail}<svg width='5'/>{a}");
        assert!(sniff(head.as_bytes()));
        assert!(port::sniff(head.as_bytes()));
        assert_eq!(
            format!("{:?}", natural(head.as_bytes())),
            format!("{:?}", port::natural(head.as_bytes()))
        );
    }
    let nested = format!("<svg><style><style></style>{a}xxxxxxxxxx</style></svg>");
    let original = xml::tokenize(&nested).unwrap_err();
    let paged = port::xml::tokenize(&nested).unwrap_err();
    assert_eq!(original.to_string(), paged.to_string());
    let entity = format!("{a}&amp;é");
    assert_eq!(
        xml::decode(&entity, 4).unwrap(),
        port::xml::decode(&entity, 4).unwrap()
    );
    let s = format!("<svg><text>&amp;{a}é<![CDATA[&{a}]]><!--x-->{a}</text></svg>");
    let left = xml::tokenize(&s).unwrap();
    let right = port::xml::tokenize(&s).unwrap();
    assert_eq!(left.events.len(), right.events.len());
    for (a, b) in left.events.iter().zip(&right.events) {
        match (a, b) {
            (xml::Event::Text(a), port::xml::Event::Text(b)) => assert!(a == b),
            _ => assert_eq!(format!("{a:?}"), format!("{b:?}")),
        }
    }
    drop((left, right));
    let text = format!("<svg><text>&amp;{a}é</text></svg>");
    let left = parse(&text).unwrap();
    let right = port::parse(&text).unwrap();
    assert!(format!("{left:?}") == format!("{right:?}"));
    println!("text {}", s.len());
}
