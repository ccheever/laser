"""Reuse the Format-7 codec lane's source selection and Rust projection."""
from pathlib import Path
import sys,os,shutil
root=Path('vendor/plan/codec/oracle').resolve()
adapter=root/'adapter'
changed=['build/codec.rs','build/decode.rs','build/methods.rs','src/projection.rs',
         'src/codec_k.rs','src/errors.rs','src/pool.rs','src/field_names.rs','src/lib.rs']

def restore(tree,rust):
    for name in changed:
        stock=rust/'plan'/name
        dest=tree/'plan'/name
        if stock.exists():shutil.copy2(stock,dest)
        else:dest.unlink(missing_ok=True)

def build(run,work,tree):
    directory=work/'plan'
    directory.mkdir(exist_ok=True)
    run('python3','-B','oracle/plan.py',directory)
    run(os.environ['LASER'],'build',directory/'image.lsrk','--lean','--release',
        '--emit-abi',directory/'imageabi','--static-lib',directory/'libimage.a')
    if tree is None:return
    from adapter.trace import trace
    image=directory/'imageabi/image.rs'
    image.write_text(trace(image,work,codec=True).read_text())
    os.environ['PLAN_ABI']=str(directory)
    os.environ['PLAN_RUSTC']='rustc'
    # Stage the upstream CLI in scratch. It writes only to its overlay.
    temp=directory/'overlay'
    if temp.exists():shutil.rmtree(temp)
    run('python3','-B',adapter/'overlay.py',cwd=directory)
    for name in changed:shutil.copyfile(temp/'plan'/name,tree/'plan'/name)
    os.environ['RUSTDOCFLAGS']+=' -Ldependency='+str(directory)
    return len(changed)

if __name__=='__main__':
    sys.path.insert(0,str(root))
    from source import source
    entry='\n'.join((adapter/(n+'.lsrk')).read_text() for n in ['encode','decode','catalog'])
    (Path(sys.argv[1])/'image.lsrk').write_text(source(entry,['plan_table_name','plan_codec_table_digest']))
