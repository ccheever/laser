"""Test-only instrumentation, installed in scratch after compiling the K library."""
from pathlib import Path
import os, re, shutil, subprocess
here=Path(__file__).resolve().parent

def bindings(work):
    # Instrument the generated safe wrappers. Count only a successful return
    # from K. Each fresh process can bypass one entry before its native call.
    names=set()
    def insert(m):
        head,name,body=m.groups()
        names.add(name)
        assert body.count("LaserError::from_status(st)?;")==1
        return head+'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    if crate::graphics_skip() == "NAME" {
        ONCE.call_once(||eprintln!("BYPASS NAME"));
        return Ok(Default::default());
    }
'''.replace('NAME',name)+body+'''
    ONCE.call_once(||{
        if let Some(dir)=std::env::var_os("GRAPHICS_TRACE") {
            std::fs::write(std::path::Path::new(&dir).join("NAME"),b"returned").unwrap();
        }
    });'''.replace('NAME',name)
    raw=(work/'abi/graphics.rs').read_text()
    raw=re.sub(r'(?m)^(pub fn (cl_(?:svg|symbols)\w*)\(.*\{)((?:[^\n]*\n)*?    LaserError::from_status\(st\)\?;)',insert,raw)
    assert names
    (work/'bindings.rs').write_text(raw+'''
fn graphics_skip() -> &'static str {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SKIP.get_or_init(||std::env::var("GRAPHICS_SKIP").unwrap_or_default())
}
''')
    return names

def expected(tree,lower):
    # No reference implementations in either stock suite. For the final
    # differential pass only, keep private Rust helpers in a separate module.
    src=tree/'contract/lower/src'
    raw=(src/'svg.rs').read_text().split('/// SVG children after conditions')[0]
    raw=re.sub(r'\b(declare_keyframes|check_svg|check_animation_names|check_timeline_rows|compose_animation)\(',r'rust_\1(',raw)
    (lower/'svg/graphics_audit.rs').write_text(raw+(here/'generated.rs').read_text())
    with (lower/'svg.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="svg/graphics_audit.rs"] mod graphics_audit;\n')
    shutil.copyfile(src/'symbols.rs',lower/'graphics_expected.rs')
    shutil.copytree(src/'symbols',lower/'graphics_expected')
    with (lower/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod graphics_expected;\n')

def inspect(work,lower,names,expected,run):
    trace=work/'capture.trace'
    used=set()
    for path in [lower/p for p in ('svg.rs','svg/hoist.rs','symbols.rs','symbols/ink.rs','symbols/tint.rs')]:
        used.update(re.findall(r'cl_ffi::(cl_(?:svg|symbols)\w*)\(',path.read_text()))
    # Five exports are internal K helpers or direct K probes. All remaining
    # graphics exports must be reached from the installed Rust adapter.
    required=names-{'cl_symbols_symbol','cl_symbols_tinted','cl_svg_frame_start','cl_svg_frame_attr','cl_svg_content'}
    assert used==required,used^required
    hits={p.name for p in trace.iterdir()}
    assert used<=hits,used-hits
    log=(work/'adapter_capture.log').read_text()
    binary=Path(re.search(r'Running unittests .*? \((.+)\)',log)[1])
    if not binary.is_absolute(): binary=work/'workspace'/binary
    assert binary.is_file(),binary
    os.environ.pop('GRAPHICS_TRACE')
    failures=[]
    for name in sorted(used):
        p=subprocess.run([binary,'graphics_','--nocapture','--test-threads=1'],
            cwd=lower.parent,env={**os.environ,'GRAPHICS_SKIP':name},text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=90)
        assert 'BYPASS '+name in p.stdout,name
        if not p.returncode and re.findall('VECTOR ([^\n]+)',p.stdout)==expected:
            failures.append(name)
    print('ABI bypass survivors',failures,flush=True)
    assert not failures,failures
    os.environ['GRAPHICS_GENERATE']='1000000'
    log=run('generated',binary,'graphics_inputs::fixtures::constant_svg_conditions_keep_state_owners_in_every_arm',
            '--nocapture','--test-threads=1',cwd=lower.parent)
    del os.environ['GRAPHICS_GENERATE']
    count=int(re.search('GENERATED (\\d+)',log)[1])
    assert count>=1000000
    return dict(bypass_rejected=sorted(used),generated_per_parser=count,seed=1254)
