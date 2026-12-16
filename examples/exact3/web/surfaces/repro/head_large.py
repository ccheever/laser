"""Compare a streaming head whose fields exceed one packed slice with Rust.

Run from the group root on a 64-bit machine after check.sh. The inline
style has 2**32 + 1 bytes, so the adapter must take the windowed path.
Each side's four outputs are compared by length and digest, and Rust's are
dropped before K runs. Expect a peak of about 16 GB, from the input, Rust's
escaped copy and its head string. A discrepancy exits nonzero.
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
    let size = (1usize << 32) + 1;
    let mut css = "a".repeat(size - 16);
    css.push_str("</StYlE><!--\\u{e9}a");
    assert_eq!(css.len(), size);
    let cfg = sdui::stream::StreamingHeadConfig {
        import_map: BTreeMap::from([("x".to_owned(), ("/x.js".to_owned(), "d".to_owned()))]),
        stream_script_src: "/s&\\"".into(),
        inline_css: Some(css),
        frame_origins: vec!["https://a.b".into()],
    };
    let summary = |out: &sdui::stream::StreamingHeadOutput| {
        [&out.head_html, &out.csp_header, &out.import_map_sha256, &out.stream_script_sri]
            .map(|s| (s.len(), sdui::stream::sha256_b64(s.as_bytes())))
    };
    let expected = summary(&sdui::stream::emit_streaming_document_head(&cfg).unwrap());
    println!("Rust head {expected:?}");
    let actual = summary(&adapted::stream::emit_streaming_document_head(&cfg).unwrap());
    println!("K head {actual:?}");
    assert_eq!(actual, expected);
    println!("matches: head=true");
}
'''
with tempfile.TemporaryDirectory(dir=root) as temp:
    libs = link.libraries(tree) + ['-L', root, '-lstatic=surfaces']
    trial = link.compile_rs(Path(temp), libs, 'head_large', source)
    sys.exit(subprocess.run([trial]).returncode)
