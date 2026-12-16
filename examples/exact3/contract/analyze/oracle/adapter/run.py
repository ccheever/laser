from pathlib import Path
import sys,re,os,shutil,subprocess
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent))
from seeds import mutate
d=Path(os.environ['TMPDIR'])
build=d/'integration'
def run(*cmd,cwd=d):
    print(*cmd,flush=True)
    subprocess.run(cmd,cwd=cwd,check=True)
run('python3',here.parent/'setup.py','integration')
src=(d/'ca.lsrk').read_text()
body=(here.parents[1]/'rereads.lsrk').read_text().expandtabs(2)
copies=''
for j in range(4):
    part=mutate(body,j)
    part=part[part.index('fn ca_previous('):]
    for name in re.findall('fn (ca_\\w+)\\(',part):
        part=part.replace(name+'(',name+str(j)+'(')
    copies+=part+'\n'
    src=src.replace('  if op==3:',f'  if op=={100+j}: return ca_read_after_assign{j}(x:, edit w:, edit d:, start: 0)\n  if op==3:')
src=src.replace('@export_abi\npub fn ca_run',copies+'@export_abi\npub fn ca_run')
import scopes
src+=scopes.source(here.parents[1],adapter=True)
from projections import source
src+=source(here.parents[1],adapter=True)
(d/'adapter.lsrk').write_text(src)
run(os.environ['LASER'],'build','adapter.lsrk','--release','--lean','--target=native64','--emit-abi','adapter','--static-lib','libca_adapter.a')
dest=build/'contract/analyze/src'
shutil.copy(d/'adapter/adapter.rs',dest/'generated.rs')
for name in ['wire','scopes','shallow','pack','projection','tags','tables','growth']:shutil.copy(here/(name+'.rs'),dest)
for name,marker in [('gates','#[cfg(test)]\nmod tests'),('rereads','#[cfg(test)]\n#[derive(Clone, Copy, PartialEq)]')]:
    p=dest/(name+'.rs')
    original=p.read_text()
    tests=original[original.index(marker):]
    p.write_text((here/p.name).read_text()+'\n'+tests)
    assert p.read_text().endswith(tests)
p=dest/'footprint.rs'
original=p.read_text()
records=original[original.index('/// Static effect footprint'):original.index('/// Compute static footprints')]
records=records[:records.index('impl EffectFootprint')] + records[records.index('/// Static transitive'):]
p.write_text((here/p.name).read_text()+'\n'+records)
p=dest/'suggestions.rs'
original=p.read_text()
records=original[original.index('/// The code'):original.index('/// Check candidates')]
p.write_text((here/p.name).read_text()+'\n'+records)
p=dest/'lib.rs'
orig=p.read_text()
types=orig[orig.index('/// Another authored'):orig.index('impl std::fmt::Display for AnalyzeError')]
ids=sorted(set(re.findall('"analyze-[a-z-]+"',src)))
p.write_text((here/'lib.rs').read_text()+'\n'+types+'\nconst IDS:&[&str]=&['+','.join(ids)+'];\n')
(dest.parent/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=ca_adapter");}')
run('cargo','test','--locked','--offline','--no-fail-fast','-p','contract-analyze','-p','contract-lower',cwd=build)
