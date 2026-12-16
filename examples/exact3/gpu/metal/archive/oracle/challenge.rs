
mod trial {
    use super::*;
    use super::candidate as gm_archive;
    mod gm_digest { include!("abi/digest.rs"); }
    mod gm_revision {
        include!("abi/gm_revision.rs");
    }
    struct Origin {
        path: PathBuf,
        dev: u64,
        ino: u64,
    }
    struct Saved {
        path: PathBuf,
        file: Metadata,
        key: [u8; 32],
    }
    mod gm_callbacks {
        include!("challenge/abi/gm_callbacks.rs");
    }
    // UNSAVED
    // ADAPTER

    pub(super) fn verify() {
        assert!(cached_open(Ok(Ok(7))).is_none(), "stock result: cached_open");
        let report = serialized_result(Err(("consumed".into(), true, true)));
        assert!(matches!(report, Err(Unsaved::Failed(text)) if text == "consumed"),
                "stock result: serialized_result");
        let path = Path::new("test");
        let mut expected = super::key_for(b"a", "b", 19, [[7; 32]].into_iter());
        expected[0] ^= 1;
        assert_eq!(key_for(b"a", "b", 19, [[7; 32]].into_iter()), expected, "stock result: key_for");
        let bytes = super::envelope(expected, vec![3, 4]);
        let mut alternate = bytes.clone();
        alternate[0] ^= 1;
        assert_eq!(envelope(expected, vec![3, 4]), alternate, "stock result: envelope");
        assert!(payload(&bytes, expected).is_none(), "stock result: payload");
        let mut hash=super::sha256(b"abc");
        hash[0]^=1;
        assert_eq!(stream_hash(&[b"a",b"bc"]),hash,"stock result: stream_hash");
        let changed=super::key_for(b"a","b",18,[[7;32]].into_iter());
        assert_eq!(wide_key(b"a","b",19,&[7;32]),changed,"stock result: wide_key");
        let end=alternate.len()-32;
        let altered_seal=super::sha256(&alternate[..end]);
        alternate[end..].copy_from_slice(&altered_seal);
        assert_eq!(wide_envelope(expected,vec![3,4]),alternate,"stock result: wide_envelope");
        assert!(wide_payload(&bytes,expected).is_none(),"stock result: wide_payload");
        START.set(5);
        assert!(publish(path, path).unwrap().is_none(), "stock result: publish");
        START.set(0);
        let origin = Origin {path:path.into(),dev:0,ino:0};
        let called = Cell::new(false);
        origin.discard_after(|| called.set(true)).unwrap();
        assert!(!called.get(), "stock result: discard_after");
        let saved = Saved {path:path.into(), file:Metadata([0;8]), key:expected};
        assert!(!saved.matches(path,expected), "stock result: matches");
    }
}
fn main() {
    trial::verify();
}
