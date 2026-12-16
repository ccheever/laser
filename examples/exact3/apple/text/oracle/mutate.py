"""Test mutated implementations against the same committed observations."""
from replay import *
import ascii as glyph
import csv

def owner_test():
    shutil.copyfile(root/'oracle/owner.rs',work/'owner.rs')
    run(['rustc','--edition=2021','owner.rs','-Lnative=.','-lstatic=styled','-lstatic=bucket','-o','owner'])
    run(['./owner'])

def mutation_source(name):
    if name in ('tier2','corpus'):
        import wire
        return tier_source()+wire.wire_tests()
    if name=='ascii':
        glyph_tests,_=glyph.replay((root/'oracle/glyphs.txt').read_text())
        return glyph.code()+glyph_tests+''.join(glyph.sources())
    if name=='styled':return portable()+tests()+(root/'oracle/private.lsrk').read_text()
    if name=='cache':return portable()+cache()+(root/'oracle/private.lsrk').read_text()
    if name=='callback':return providers()+library('styled')+library('callback')
    if name=='bucket':return providers()+library('cache')+library('bucket')
    raise ValueError(name)

def sweep(name):
    path=work/('sweep_'+name)
    if path.exists():shutil.rmtree(path)
    path.mkdir()
    before,after=mutation_source(name).split(library(name))
    (path/'before.inc').write_text(before)
    (path/'after.inc').write_text(after)
    for n in ['types.lsrk','fields.lsrk']:shutil.copyfile(work/n,path/n)
    shutil.copyfile(root/'lib'/(name+'.lsrk'),path/(name+'.lsrk'))
    driver='''from pathlib import Path
import os, subprocess
def run(*args):
    subprocess.run(args,check=True)
laser=os.environ["LASER"]
name=%r
src=Path("before.inc").read_text()+Path(name+".lsrk").read_text()+Path("after.inc").read_text()
'''%name
    if name in ('callback','bucket'):
        shutil.copyfile(root/'oracle/owner.rs',path/'owner.rs')
        target='styled' if name=='callback' else 'bucket'
        other='bucket' if name=='callback' else 'styled'
        shutil.copytree(work/(other+'abi'),path/(other+'abi'))
        shutil.copyfile(work/('lib'+other+'.a'),path/('lib'+other+'.a'))
        driver+='''
target=%r
Path(target+".lsrk").write_text(src)
run(laser,"build",target+".lsrk","--owner",%r,"--release","--lean","--emit-abi",target+"abi","--static-lib","lib"+target+".a")
run("rustc","--edition=2021","owner.rs","-Lnative=.","-lstatic=styled","-lstatic=bucket","-o","owner")
run("./owner")
'''%(target,'AppleStyled' if target=='styled' else 'AppleBucket')
    else:
        shutil.copyfile(root.parent/'oracle/wasm.js',path/'wasm.js')
        driver+='''
Path("run.lsrk").write_text(src)
run(laser,"build","run.lsrk","--target=wasm32","--lean","--release","-o","run.wasm")
run("node","wasm.js","run.wasm")
'''
    (path/'run.py').write_text(driver)
    dest=work/(name+'.tsv')
    dest.unlink(missing_ok=True)
    args=['kmutate',name+'.lsrk','--root','.','--run','python3 -B run.py','--jobs','1','--seed','1','--max','12','--timeout','180','--out',str(dest)]
    assert subprocess.run(args,cwd=path).returncode in (0,1) and dest.exists()
    shutil.copyfile(dest,root/'oracle'/dest.name)
    return list(csv.DictReader(dest.open(),delimiter='\t'))

if __name__=='__main__':
    stage()
    owner_test()
    for name in sys.argv[1:] or ['callback','bucket','cache','styled','ascii','tier2','corpus']:
        print([x for x in sweep(name) if x['result']!='refused'],flush=True)
