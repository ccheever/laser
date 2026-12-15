"""Compile the exact embedded test blocks and scene/images with only the K adapter."""
import json,re,os,subprocess
from pathlib import Path
R=Path(os.environ['R'])
S=Path(os.environ['S'])
src=R/'kernel/schema/src'
rustc=subprocess.check_output(['rustup','which','rustc'],cwd=R,text=True).strip()
msgs=[json.loads(x) for x in subprocess.check_output(['cargo','test','--release','--offline','--locked','--no-run','-p','exact-scene-images','--message-format=json'],cwd=R,text=True).splitlines()]
out=next(Path(x['out_dir']) for x in msgs if x.get('reason')=='build-script-executed' and 'exact-scene-images' in x['package_id'])
authorities=next(Path(x['out_dir']) for x in msgs if x.get('reason')=='build-script-executed' and 'exact-schema' in x['package_id'])
generated=(authorities/'schema.rs').read_text()
decl=[]
def enum(name,source):
    body=re.search('pub enum '+name+r' \{.*?\n\}',source,re.S)[0].replace('#[default]','')
    decl.append('#[derive(Copy,Clone,Debug,Eq,PartialEq,Hash)]\n'+body)
    return body
for name in ['NodeType','StyleId','PropId','Overflow']:
    body=enum(name,generated)
    ids=re.findall(r'(\w+) = (\d+),',body)
    assert ids
    decl.append('impl '+name+' {fn decode(n:u32)->Option<Self>{match n {'+''.join(i+'=>Some(Self::'+v+'),' for v,i in ids)+'_=>None}}')
    decl.append('pub fn from_name(s:&str)->Option<Self>{Self::decode(k::sc_find(b"'+name+'",s.as_bytes()).unwrap())}}')
enum('ControlKind',(src/'control.rs').read_text())
decl.append('pub mod bars {')
enum('Bar',(src/'bars.rs').read_text())
decl.append('}')
decl.append('pub mod metric {'+re.search(r'pub const LIST_ROW_INSET: usize = \d+;',generated)[0]+'}')
(S/'declarations.rs').write_text('\n'.join(decl))
for module in ['confirmation','metrics','font_features','font_variations','symbols']:
    raw=(src/(module+'.rs')).read_bytes()
    (S/(module+'_tests.rs')).write_bytes(raw[raw.index(b'#[cfg(test)]\nmod tests'):])
args=[rustc,'--edition=2021','--crate-name','exact_schema','oracle/adapter/lib.rs','-L',S/'native','-l','static=schema','-O']
subprocess.run(args+['--test','-o',S/'integrated'],check=True)
subprocess.run([S/'integrated','--test-threads=2'],check=True)
lib=S/'libexact_schema.rlib'
subprocess.run(args+['--crate-type=rlib','-o',lib],check=True)
args=[rustc,'--edition=2021','--test','-Clto=thin','-Ccodegen-units=1','--crate-name','exact_scene_images',R/'scene/src/images.rs','--cfg','exact_scene_colours','--cfg','exact_scene_images','--cfg','feature="default"','--extern',f'exact_schema={lib}','-o',S/'scene-tests']
for x in msgs:
    if x['reason']!='compiler-artifact' or x['target']['name'] not in ['serde','serde_core','serde_derive']: continue
    if x["target"]["name"]!="serde_derive" and x["profile"]["opt_level"]!="3": continue
    path=Path(x['filenames'][0])
    args+=['-L','dependency='+str(path.parent)]
    if x['target']['name']=='serde': args+=['--extern','serde='+str(path)]
subprocess.run(args,env=dict(os.environ,OUT_DIR=str(out),CARGO_MANIFEST_DIR=str(R/'scene/images')),check=True)
subprocess.run([S/'scene-tests','--test-threads=2'],check=True)
