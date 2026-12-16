"""Use the same Cargo artifacts as the fixed-vector harvester."""
from pathlib import Path
import json, os

def compare(run,tmp):
    (tmp/'grow.rs').write_text('pub fn grow('+Path('oracle/adapter/lib.rs').read_text().split('pub fn grow(')[1])
    src=Path(os.environ['RUST_TREE'])/'web/src'
    program=Path('oracle/harvest.rs').read_text().split('fn main()')[0]
    wire=Path('oracle/wire.rs').read_text().split('fn hex')[0].replace('mod active {','pub mod active {')
    bundle=(src/'world_bundle.rs').read_text()
    bridge=bundle[bundle.index('    #[derive(serde::Deserialize)]'):bundle.index('    let bridge: Bridge')]
    preview=(src/'preview.rs').read_text()
    (tmp/'original_frame.rs').write_text(preview[preview.index('fn frame_origin('):preview.index('impl Previews {')])
    (tmp/'adapter_frame.rs').write_text(Path('oracle/adapter/frame.rs').read_text().replace('fn frame_origin(', 'pub(super) fn frame_origin('))
    code=program+Path('oracle/frames.rs').read_text()+'\n'+bridge+'\nmod original {\n'+wire+'''
    pub fn attach(b: bool, s: String) -> Result<String,String> {
        wire(&Plan{facts:Facts{worlds:Worlds(b)}},s)
    }
}
use original::active;
''' + Path('oracle/adapter/diagnostic.rs').read_text()+Path('oracle/generated.rs').read_text()
    (tmp/'generator.rs').write_text(code)
    libs=json.loads((tmp/'oracle-libs.json').read_text())
    run("rustc","--edition=2021","-O",tmp/'generator.rs',*libs,"-L",tmp,"-lstatic=webmodules","-o",tmp/'generator')
    from guards import message_probe, publication_probe
    message_probe(run,tmp,libs)
    rows=publication_probe(run,tmp,libs)
    # publication_probe asserts that each root's omission and replacement fail.
    rejected=[row['entry'] for row in rows]
    # Three branches can be absent from the crate's passing fixtures. Exercise
    # their exact adapters against the same reference in the generator.
    from guards import instrument
    guarded=instrument(tmp)
    probe=code.replace('include!("webmodules.rs");','include!("guarded.rs");').replace(
        'for i in 0..1_000_000 {','for i in 0..1024 {')
    (tmp/'guard-generator.rs').write_text(probe+'\nfn observed(_: &str) {}\n')
    guard=tmp/'guard-generator'
    run("rustc","--edition=2021","-O",tmp/'guard-generator.rs',*libs,"-L",tmp,"-lstatic=webmodules","-o",guard)
    control=[json.loads(line) for line in run(guard).splitlines()]
    assert control and all(r['different']==0 and r['cases']==1024 for r in control)
    import subprocess
    for name in ('web_preview_admit','web_preview_policy','web_world_bridge_diagnostic'):
        reply=subprocess.run([guard],env=dict(os.environ,MODULES_SKIP=name),capture_output=True,text=True)
        assert reply.returncode and '424242' in reply.stderr,(name,reply.stderr)
        rejected.append(name)
    (tmp/'generated-guards.json').write_text(json.dumps(rejected))
    for line in run(tmp/'generator').splitlines():
        print(line,flush=True)
        rows.append(json.loads(line))
    assert rows and all(row['cases']>=1_000_000 for row in rows)
    assert len({r['entry'] for r in rows})==len(rows)
    return rows

if __name__=='__main__':
    import check
    compare(check.run,check.tmp)
