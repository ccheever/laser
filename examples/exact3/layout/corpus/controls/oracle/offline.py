"""Run the stored control cases with the K production adapter."""
from group import *
import re
from overlay import install
from source import folder

stage=OUT/'controls_offline-src/corpus/src'
(stage/'controls').mkdir(parents=True,exist_ok=True)
# The independent check uses the pinned SHA path. The root check also
# substitutes the captures group's digest implementation.
install(stage,SRC,integrated=False)
mods={}
calls=[]
for p in (stage/'controls').glob('*.rs'):
    if p.stem=='lc_controls': continue
    s=p.read_text()
    if p.stem in ['tests','effect_controls','flex_keywords']:
        names=re.findall(r'#\[test\]\s+fn (\w+)\(',s)
        calls.extend(p.stem+'::'+n for n in names)
        s=re.sub(r'#\[test\]\s+fn (\w+)\(',r'pub(super) fn \1(',s)
    mods['controls/'+p.name]=lambda _,text=s:text
assert len(calls)==6,calls
top=mods['controls/mod.rs']('')+'\npub fn check_originals(){\n'+'\n'.join(c+'();' for c in calls)+'\n}'
mods['controls/mod.rs']=lambda _:top
main='mod lc {include!(concat!(env!("LC_LIB"),"/controls.rs"));}\nfn main(){controls::check_originals();}'
exe=compile_oracle('controls_offline',main,mods,['controls'])
run(exe)
print('Passed',calls,flush=True)
if 'record' in sys.argv:
    path=folder.parent/'evidence.json'
    report=json.loads(path.read_text())
    assert report['source_sha256']==hashlib.sha256((OUT/'controls.lsrk').read_bytes()).hexdigest()
    report['commands'].extend(COMMANDS)
    report['offline']=calls
    path.write_text(json.dumps(report,indent=2)+'\n')
