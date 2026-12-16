"""Test mutated implementations against the same committed observations."""
from replay import *
import ascii as glyph
import csv, stamps

def owner_test():
    shutil.copyfile(root/'oracle/owner.rs',work/'owner.rs')
    run(['rustc','--edition=2021','owner.rs','-Lnative=.','-lstatic=styled','-lstatic=bucket','-o','owner'])
    run(['./owner'])

def driver_text(name):
    text=(root/'oracle'/(name+'.rs')).read_text()
    if name=='flow':
        src=(Path(os.environ['RUST_TREE'])/'apple/src/tier2_text.rs').read_text()
        header=src[src.index('    let total_height ='):src.index('    *out_len = wire.len();')]
        text=text.replace('// HEADER',header.replace('wire[','expected[').replace('corpus.paragraphs','rows').replace('STRESS_PARAGRAPH_GAP','10.0'))
    return text

def generated(name,count):
    (work/(name+'.rs')).write_text(driver_text(name))
    run(['rustc','--edition=2021','-O',name+'.rs','-Lnative=.','-lstatic='+name,'-o',name+'_test'])
    n=int(run(['./'+name+'_test',str(count)]))
    assert n>=count
    return n

def mutation_source(name):
    if name in ('flow','fonts'):return extra_source(name)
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
    if name in ('flow','fonts'):
        shutil.copyfile(work/'blocks.lsrk',path/'blocks.lsrk')
        (path/'driver.rs').write_text(driver_text(name))
        driver+="""
Path(name+".lsrk").write_text(src)
run(laser,"build",name+".lsrk","--owner","AppleText"+name.title(),"--release","--lean","--emit-abi",name+"abi","--static-lib","lib"+name+".a")
run("rustc","--edition=2021","driver.rs","-Lnative=.","-lstatic="+name,"-o","driver")
run("./driver","2048")
"""
    elif name in ('callback','bucket'):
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
    stamps.stamp(name)
    return list(csv.DictReader(dest.open(),delimiter='\t'))

if __name__=='__main__':
    stage()
    owner_test()
    if not sys.argv[1:]:stamps.stamp('measure')
    for name in sys.argv[1:] or ['flow','fonts','callback','bucket','cache','styled','ascii','tier2','corpus']:
        print([x for x in sweep(name) if x['result']!='refused'],flush=True)
