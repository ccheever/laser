"""Reproduce the two packed ABI limits against the actual Rust reference.

Run from the group root on a 64-bit machine after check.sh. A discrepancy
exits nonzero. Both arms receive a single field of exactly 2**32 bytes.
"""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
import link, publish, verify

root = (Path(os.environ['CARGO_TARGET_DIR']) / 'surfaces').resolve()
tree = Path(os.environ['RUST_TREE'])
os.environ.setdefault('CARGO_PROFILE_DEV_DEBUG', '0')
os.environ['TMPDIR'] = os.environ['SURFACES_ARCHIVE'] = str(root)
source = publish.reference(tree).replace('fn main(){plans();', 'fn fixed_vectors(){plans();')
source += '''
mod surfaces { include!(concat!(env!("SURFACES_ARCHIVE"), "/abi/surfaces.rs")); }
mod adapted {
''' + verify.adapter_source().replace('surfaces::', 'crate::surfaces::') + '''
}

fn main() {
    let size = 1usize << 32;
    let docs = BTreeSet::new();
    let fixture = || BTreeMap::from([("blob.bin".to_owned(), vec![0u8; size])]);
    let mut expected = fixture();
    reference::attach(&docs, &mut expected).unwrap();
    assert_eq!(expected["blob.bin"].len(), size);
    println!("Rust attach succeeded with {size} opaque bytes");
    let files = std::panic::catch_unwind(|| {
        let mut candidate = fixture();
        adapted::publish::attach(&docs, &mut candidate).unwrap();
        assert!(candidate == expected);
    });
    drop(expected);
    let cfg = sdui::stream::StreamingHeadConfig {
        import_map: BTreeMap::new(),
        stream_script_src: "/stream.mjs".into(),
        inline_css: None,
        frame_origins: vec![String::from_utf8(vec![0u8; size]).unwrap()],
    };
    let error = sdui::stream::emit_streaming_document_head(&cfg);
    assert_eq!(error, Err(chunk_api::CspError::InvalidFrameOrigin));
    println!("Rust head returned {error:?} with {size} origin bytes");
    let head = std::panic::catch_unwind(|| {
        assert_eq!(adapted::stream::emit_streaming_document_head(&cfg), error);
    });
    println!("matches: attach={} head={}", files.is_ok(), head.is_ok());
    assert!(files.is_ok() && head.is_ok());
}
'''
with tempfile.TemporaryDirectory(dir=root) as temp:
    libs = link.libraries(tree) + ['-L', root, '-lstatic=surfaces']
    trial = link.compile_rs(Path(temp), libs, 'packed', source)
    sys.exit(subprocess.run([trial]).returncode)
