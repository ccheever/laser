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
