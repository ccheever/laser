"""Optional 64-bit large-field trial, using the archive from check.sh."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
import link

root = (Path(os.environ['CARGO_TARGET_DIR']) / 'surfaces').resolve()
tree = Path(os.environ['RUST_TREE'])
os.environ.setdefault('CARGO_PROFILE_DEV_DEBUG', '0')
os.environ['TMPDIR'] = str(root)
source = '''
mod surfaces { include!(concat!(env!("SURFACES_ARCHIVE"), "/abi/surfaces.rs")); }
use exact_static_web::sdui;
mod adapted {
    use crate::surfaces;
''' + Path('oracle/adapter/module.rs').read_text() + Path('oracle/adapter/brotli.rs').read_text() + '''
    pub mod stream {
        use crate::surfaces;
        use crate::sdui::stream::{StreamingHeadConfig, StreamingHeadOutput};
        use exact_static_web::chunk_api::CspError;
''' + Path('oracle/adapter/stream.rs').read_text() + '''
    }
}

fn main() {
    let mut text = " ".repeat(1usize << 32);
    // The normal adapter uses windows at u32::MAX. Exercise the public
    // single-slice endpoint directly at its last representable length.
    let single = &text[..u32::MAX as usize];
    assert!(sdui::emit_module_js(single).is_empty());
    let n = surfaces::web_emit_module_js(single.as_bytes(), &mut []).unwrap();
    assert_eq!(n, 0);
    println!("{} bytes, empty output at last single-slice length", single.len());
    if std::env::args().nth(1).as_deref() == Some("single") { return; }
    text.push_str(" 例 + 3 ");
    let js = sdui::emit_module_js(&text);
    assert_eq!(adapted::emit_module_js(&text), js);
    println!("{} bytes, module {:?}", text.len(), js);
    let size = sdui::brotli_size(&text);
    assert_eq!(adapted::brotli_size(&text), size);
    println!("compressed {size}");
    let digest = sdui::stream::sha256_b64(text.as_bytes());
    assert_eq!(adapted::stream::sha256_b64(text.as_bytes()), digest);
    println!("digest {digest}");
}
'''
os.environ['SURFACES_ARCHIVE'] = str(root)
with tempfile.TemporaryDirectory(dir=root) as temp:
    libs = link.libraries(tree) + ['-L', root, '-lstatic=surfaces']
    trial = link.compile_rs(Path(temp), libs, 'huge', source)
    subprocess.run([trial, *sys.argv[1:]], check=True)
