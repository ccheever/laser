"""Compile a generated-input driver against the original package and native K."""
from pathlib import Path


def prepare(examples, orig):
    # Keep the reference algorithms and serde on the Rust side of the test.
    # Substitute an in-memory file only, avoiding millions of filesystem calls.
    def function(file, name):
        body=(orig/file).read_text()
        start=body.index('fn '+name+'(')
        return body[start:body.index('\n}',start)+2]+'\n'
    refs='mod memory {\nuse super::*;\nuse local::AppleAccess;\nuse std::path::Path;\n'
    for file,name in [('local/release.rs','protocol_routes'), ('local/release.rs','swift_pins'),
                      ('local/apple.rs','apple_access'), ('local.rs','android_permissions')]:
        f=function(file,name).replace('app: &Path','bytes: &[u8]')
        if name=='protocol_routes':
            f=f[:f.index('    let path')]+'    let manifest: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;\n'+f[f.index('    let mut schemes'):]
        if name=='swift_pins':
            f=f.replace('child(&app.join("modules"), "Package.resolved")?', 'Path::new("Package.resolved")')
            f=f.replace('&fs::read(&path).map_err(|e| e.to_string())?', 'bytes')
        if name=='apple_access':
            f=f.replace('    let bytes = fs::read(child(app, "app.json")?).map_err(|e| e.to_string())?;\n','')
            f=f.replace('protocol_routes(app)?','protocol_routes(bytes)?')
        if name=='android_permissions':
            f=f.replace('    let file = child(app, "app.json")?;\n','')
            f=f.replace('&fs::read(file).map_err(|e| e.to_string())?', 'bytes')
        assert 'fs::' not in f and 'child(' not in f
        refs+='pub(super) '+f
    vectors=(examples/'vectors.rs').read_text()
    start=vectors.index('reference::read(s,id).map(')
    answer=vectors[start:vectors.index(';\n        vector("parse_read"',start)]
    refs+='}\nfn contract(s:&str,id:&str)->Result<String,String>{'+answer+'}\n'
    body='#![allow(dead_code,unused_imports)]\n'+vectors.replace('fn main() {','fn fixed_cases() {',1)
    (examples/'grammar.rs').write_text(body+refs+Path('oracle/grammar.inc').read_text())
    rng=Path('oracle/grammar.inc').read_text().split('#[derive(Default)]\nstruct Compare')[0]
    (examples/'review.rs').write_text(body+refs+rng+Path('oracle/review.inc').read_text()+
                                      Path('oracle/review_main.inc').read_text())
    (examples/'review-cases.hex').write_bytes(Path('oracle/review-cases.hex').read_bytes())
