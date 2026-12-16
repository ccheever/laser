"""Harvest subscription edits and sorted callbacks from the exact Rust bodies."""
from pathlib import Path
import json
import os

def harvest(work,group,record,run):
    game=Path(os.environ['RUST_TREE']).resolve()/'game'
    src=game/'render-core/src'
    p=(src/'renderer/pose_map.rs').read_text()
    s=(src/'records.rs').read_text()
    step=p[p.index('let step ='):p.index('            if let (0, None')]
    update=p[p.index('            self.extra[r].resize_with'):p.rindex('\n        }')]
    move=p[p.index('                let key = (*scope'):p.index('\n            }\n        }\n    }\n\n    pub(crate) fn update')]
    enum=s[s.index('pub(crate) enum PoseUse'):s.index('\n}',s.index('pub(crate) enum PoseUse'))+2]
    original='#[derive(Clone,Copy,PartialEq,Eq)]\n'+enum+'''
impl Rows {
 fn update(&mut self,added:bool,producer:usize,scope:Scope,owner:Owner,record:PoseUse) {
  let (r,i)=(1usize,0usize);
''' +step+update+'''
 }
 fn notify(&mut self,scope:Scope,owner:&Owner){
  let scope=&scope;
''' +move.replace('slots[*p].moved','self.moved')+'\n}}\n'
    (work/'pose_original.rs').write_text(original)
    (work/'extra.rs').write_bytes((group/'oracle/extra.rs').read_bytes())
    core=run('cargo','build','--manifest-path',str(game/'Cargo.toml'),'--offline','--locked','--release',
             '-p','exact-game-render-core','--message-format=json')
    lib=next(Path(f) for line in core.splitlines() if line.startswith('{')
             for f in json.loads(line).get('filenames',[]) if f.endswith('.rlib') and 'libexact_game_core-' in f)
    dirs=sorted({str(Path(f).parent) for line in core.splitlines() if line.startswith('{')
                 for f in json.loads(line).get('filenames',[])})
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','extra.rs','--extern',
        'exact_game_core='+str(lib),*['-Ldependency='+d for d in dirs],'-o','extra')
    trace=run('./extra')
    file=group/'oracle/extra.txt'
    if record:file.write_text(trace)
    assert trace==file.read_text()
    lines=trace.splitlines()
    assert len(lines)>128 and len(lines)==128+int(lines[127].split()[-1])
    vals=bytes(int(n) for n in trace.split())
    return len(lines),'b"'+''.join('\\x%02x'%x for x in vals)+'"'
