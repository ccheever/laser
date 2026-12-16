"""Build the glyph owner in the calling engine's private stage directory."""
import json
import os
from pathlib import Path
import re

here=Path(__file__).resolve().parents[1]

def prefix():
    from groups import fragment
    paths=[here.parent/'shared'/(mod+'.lsrk') for mod in ['flow', 'columns', 'levels', 'breaks', 'runs', 'safety', 'discretionary', 'prepared_refs', 'shape_wait', 'placements', 'paint_state', 'alignment_map', 'piece_map']]
    paths.insert(-3,here/'ends.lsrk')
    return '\n'.join(fragment(p).replace('@export_abi\n','') for p in paths)

def build(engine):
    from groups import fragment
    from run import run, scratch, laser
    owner='te_ink'
    path=scratch/(owner+'.lsrk')
    path.write_text(prefix()+'\n'+fragment(here/'ink.lsrk'))
    data=json.loads(run(laser,'build',path.name,'--owner','TeInkBank','--lean','--release',
                        '--emit-abi',owner,'--static-lib','libte_ink.a','--json'))
    assert data['verification_mode']=='lean4'
    binding=scratch/owner/(owner+'.rs')
    raw=binding.read_text()
    entries=[]
    def mark(m):
        name=owner+'_'+m[2]
        entries.append(name)
        return m[1]+'''
        static SEEN: std::sync::Once=std::sync::Once::new();
        SEEN.call_once(|| {
            let _=std::fs::write(concat!(env!("TMPDIR"),"/called/NAME"), b"");
        });
'''.replace("NAME",name)
    instrumented=re.sub(r'(?ms)(^    pub fn r#(\w+)\([^\n]+\{\n(?:(?!^    \}).)*?^        status\(.*?\)\?;)',mark,raw)
    assert sorted(entries)==sorted(n for n in (here/'oracle/native.txt').read_text().split() if n.startswith('te_ink_'))
    if os.environ.get('TE_PAINT_BENCH')!='1':
        binding.write_text(instrumented)
    run('rustc','--crate-type=rlib','--crate-name',owner,'--edition=2021','-O','-L','native=.','-l','static=te_ink','te_ink/te_ink.rs','-o','libte_ink.rlib')
    proof=data['lean_ir']
    (scratch/'ink.json').write_text(json.dumps(dict(approved=proof['approved'],residual=proof['total']-proof['approved'],entries=entries)))
    buildfile=engine.parent/'build.rs'
    if not buildfile.exists():
        buildfile.write_text('fn main(){println!("cargo:rustc-link-search=crate={}",env!("TMPDIR"));}\n')
