"""Replay the two cfg-gated tests up to the last os-text call.

Replay::new_with_rasterizer consumes the rasterizer synchronously. Metal
submission and texture readback require an actual macOS device.
"""
import shutil
import re
from runtime import hits

def prepare(game,work):
    src=game/"os-text/src"
    ref=work/"reference_text"
    ref.mkdir(exist_ok=True)
    for f in ("decode.rs","fallback.rs"):
        shutil.copyfile(src/f,ref/f)
    shutil.copyfile(work/"stock_apple.rs",ref/"apple_ffi.rs")
    (ref/"lib.rs").write_text((src/"lib.rs").read_text().replace('target_vendor = "apple"', 'all()'))
    tests=(game/"os-text/tests/os_glyphs.rs").read_text()
    names=re.findall(r'^fn (coretext_\w+)\(\) \{',tests,re.M)
    assert len(names)==2
    first=tests[tests.index("fn "+names[0]):tests.index('#[cfg(target_os = "macos")]')]
    metal=tests[tests.index("fn "+names[1]):]
    # The handles, paint list and call arguments come from the Rust test.
    # Omit only the device setup, shader keys and later GPU commands.
    second=("fn "+names[1]+"() {\n"
            +metal[metal.index("    let (w, h)"):metal.index("    let init =")]
            +metal[metal.index("    let mut engine"):metal.index("    let mut painter")]
            +next(line for line in metal.splitlines(True) if "Replay::new_with_rasterizer" in line)
            +"    assert!(engine.rasterize_calls()>0);\n}\n")
    assert "engine." not in metal[metal.index("    let deadline"):]
    common="""use exact_gpu_painter::{decode_exgl, encode_exgl_v3, GlyphFormat, GlyphRasterizer,
        EXGL_DECO_UNDERLINE, Replay, PaintList, Color as PaintColor};
    use exact_gpu_device::Handle;
    use std::collections::BTreeSet;
    """+first+second
    body='#[path="reference_text/lib.rs"] mod reference_text;\n'
    for mode,engine in [('stock','crate::reference_text'),('port','crate')]:
        body+='mod '+mode+'_cases { use '+engine+'::OsGlyphEngine;\n'+common
        body+='pub fn run(i:usize){match i {0=>'+names[0]+'(),1=>'+names[1]+'(),_=>unreachable!()}}}\n'
    body+="""
fn check_case(i:usize) {
    with(|c|*c=Case::standard());
    stock_cases::run(i);
    let expected=take();
    with(|c|*c=Case::standard());
    port_cases::run(i);
    assert_eq!(expected,take());
}
"""
    probe=work/'apple_probe.rs'
    code=probe.read_text().replace("fn main() {",'''fn main() {
    if let Some(idx)=std::env::args().nth(1).and_then(|s|s.strip_prefix("case-").map(str::to_owned)) {
        return check_case(idx.parse().unwrap())
    }''')
    probe.write_text(code+body)
    return names

ENGINE=["got_install","got_shape_request","got_doc_next","got_doc_finish","got_lookup","got_store"]

def verify(run,binary,names,required,info):
    import os
    result={}
    for i,name in enumerate(names):
        case="case-"+str(i)
        called=hits(run(binary,case).stdout)
        assert set(ENGINE+required)-{"got_apple_info"}<=called,(name,called)
        refused=[]
        for entry in ("got_apple_step","got_apple_raster"):
            os.environ["PORT_SKIP_ENTRY"]=entry
            try:
                trial=run(binary,case,allow=True)
            finally:
                del os.environ["PORT_SKIP_ENTRY"]
            assert trial.returncode and "@skip="+entry+"\n" in trial.stdout and entry not in hits(trial.stdout)
            refused.append(entry)
        result[name]=dict(calls=sorted(called),refused=refused)
    info["scripted_apple_test_inputs"]=result
    print("Scripted test inputs through painter preparation",len(result),flush=True)
