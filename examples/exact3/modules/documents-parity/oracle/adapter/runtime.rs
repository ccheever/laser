use super::*;

#[test]
fn policy_and_short_reads() {
    for tag in 0..4 {
        let mut bytes = [0; 128];
        let n = k::doc_policy(tag, true, &mut bytes).unwrap();
        let policy: FileStoragePolicy = serde_json::from_slice(&bytes[..n as usize]).unwrap();
        assert_eq!(policy.ios_protection as u32, tag);
        assert_eq!(
            k::doc_parse_policy(&serde_json::to_vec(&policy).unwrap(), &mut [0; 128]).unwrap(),
            tag + 4
        );
    }
    let mut stream = StreamingMultipartReader::new(
        "b",
        vec![MultipartPart::Stream {
            name: "s".into(),
            filename: "f".into(),
            content_type: "x".into(),
            reader: Box::new(io::Cursor::new(b"OK")),
        }],
    )
    .unwrap();
    assert_eq!(
        stream.content_type_header(),
        "multipart/form-data; boundary=b"
    );
    let mut bytes = vec![];
    let mut buf = [0];
    while stream.read(&mut buf).unwrap() != 0 {
        bytes.push(buf[0]);
        assert_eq!(stream.read(&mut []).unwrap(), 0);
    }
    assert_eq!(bytes,b"--b\r\nContent-Disposition: form-data; name=\"s\"; filename=\"f\"\r\nContent-Type: x\r\n\r\nOK\r\n--b--\r\n");
}

#[test]
#[should_panic(expected = "attempt to add with overflow")]
fn exhausted_document() {
    let path = std::env::temp_dir().join(format!("exhausted-{}", std::process::id()));
    let mut store = CrossPlatformKeptStore::open(path).unwrap();
    assert!(store.is_empty());
    store.index[0] = u64::MAX;
    assert!(matches!(
        store.keep(
            "",
            false,
            KeptDocumentIdentity::LinuxXdgPortal {
                portal_doc_id: String::new()
            }
        ),
        Err(InvalidPortalId(_))
    ));
    store
        .keep(
            "",
            false,
            KeptDocumentIdentity::Posix {
                device: 1,
                inode: 0,
            },
        )
        .unwrap();
}

#[test]
fn projections_follow_slot_changes() {
    let path = std::env::temp_dir().join(format!("views-{}", std::process::id()));
    let mut store = CrossPlatformKeptStore::open(&path).unwrap();
    let id = KeptDocumentIdentity::LinuxXdgPortal {
        portal_doc_id: "ab-2".into(),
    };
    // A loaded manifest can choose an occupied or out-of-order next number.
    store.index[0] = 7;
    store.keep("first", false, id.clone()).unwrap();
    assert_eq!(store.get(7).unwrap().display_name, "first");
    store.index[0] = 3;
    store.keep("lower", false, id.clone()).unwrap();
    assert_eq!(store.get(7).unwrap().display_name, "first");
    assert_eq!(store.get(3).unwrap().display_name, "lower");
    store.index[0] = 7;
    store.keep("replaced", true, id).unwrap();
    assert_eq!(store.len(), 2);
    assert_eq!(store.get(7).unwrap().display_name, "replaced");
    assert_eq!(store.get(3).unwrap().display_name, "lower");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn paged_reopen_and_replace() {
    let path = std::env::temp_dir().join(format!("pages-{}", std::process::id()));
    let id = KeptDocumentIdentity::LinuxXdgPortal {
        portal_doc_id: "ab".into(),
    };
    let mut direct = CrossPlatformKeptStore::open(&path).unwrap();
    direct.index[0] = 7;
    direct.keep("a  b", false, id.clone()).unwrap();
    direct.index[0] = 3;
    direct.keep("c\"\\😀", false, id.clone()).unwrap();
    let raw = fs::read(&path).unwrap();
    for width in [1, 2, 7, 64] {
        let mut paged =
            CrossPlatformKeptStore::from_parts(path.clone(), io::Cursor::new(&raw), width, 8)
                .unwrap();
        assert!(paged.paged);
        assert_eq!(paged.get(7).unwrap().display_name, "a  b");
        assert_eq!(paged.get(3).unwrap().display_name, "c\"\\😀");
        let mut regular = CrossPlatformKeptStore::from_bytes(path.clone(), true, &raw).unwrap();
        for (number, name) in [(7, "replacement"), (4, "insert"), (8, "😀")] {
            regular.index[0] = number;
            paged.index[0] = number;
            regular.keep(name, true, id.clone()).unwrap();
            let expected = fs::read(&path).unwrap();
            paged.keep(name, true, id.clone()).unwrap();
            assert_eq!(fs::read(&path).unwrap(), expected);
            assert_eq!(paged.get(number), regular.get(number));
        }
    }
    fs::remove_file(path).unwrap();
}

#[test]
fn manifest_beyond_u32() {
    // Present a 4 GiB whitespace prefix without a 4 GiB allocation or file.
    struct Input {
        at: u64,
        tail: io::Cursor<&'static [u8]>,
    }
    const PREFIX: u64 = 1 << 32;
    impl Read for Input {
        fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
            if self.at < PREFIX {
                let n = (PREFIX - self.at).min(dst.len() as u64) as usize;
                dst[..n].fill(b' ');
                self.at += n as u64;
                return Ok(n);
            }
            self.tail.read(dst)
        }
    }
    impl io::Seek for Input {
        fn seek(&mut self, _: io::SeekFrom) -> io::Result<u64> {
            panic!("the padded manifest must fit after compaction")
        }
    }
    let tail = br#"{"version":1,"next_number":1,"entries":[],"sha256":"3d254466b3f938eb2185fab67095d82ea10c0c6d8c538490c97c156ef03e90c9"}"#;
    let input = Input {
        at: 0,
        tail: io::Cursor::new(tail.as_slice()),
    };
    let store = CrossPlatformKeptStore::from_parts(PathBuf::new(), input, PART, COMPACT).unwrap();
    assert!(store.is_empty());
    assert_eq!(store.index[0], 1);
}
