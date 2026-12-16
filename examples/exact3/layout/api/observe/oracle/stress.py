"""Optional seeded comparison after the full gate, with separate Rust build trees."""
from work import *

def stress():
    root=OUT/'stress'
    root.mkdir(exist_ok=True)
    streams=[]
    for name in ('stock','integrated'):
        tree=root/name
        shutil.copytree(OUT/name,tree,dirs_exist_ok=True)
        with (tree/'layout/api/src/incremental/children.rs').open('a') as file:
            file.write('\n'+(ROOT/'oracle/bookmark_stress.rs').read_text())
        path=root/(name+'.bin')
        streams.append(path)
        env=dict(os.environ,OBS_STREAM=str(path),CARGO_TARGET_DIR=str(root/('build-'+name)))
        if name=='integrated':
            env['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join([f'-Ldependency={OUT}',f'--extern=observe_k={OUT}/libobserve_k.rlib'])
        log=run('cargo','test','--offline','--locked','-p','exact-layout','--lib','bookmark_stress',
                '--','--test-threads=1',cwd=tree,env=env)
        assert 'bookmark_stress ... ok' in log
        print(name,path.stat().st_size,'bytes',flush=True)
    with streams[0].open('rb') as rust,streams[1].open('rb') as k:
        n=0
        while True:
            seed=rust.read(8)
            if not seed:break
            found=rust.read(8)
            payload=rust.read(40) if int.from_bytes(found,'little') else b''
            count=int.from_bytes(payload[-8:],'little')
            expected=seed+found+payload+rust.read(8*count+16)
            actual=k.read(len(expected))
            assert actual==expected,(n,int.from_bytes(seed,'little'),expected.hex(),actual.hex())
            n+=1
        assert n and not k.read(1)
        print(n,'bookmark operations matched')

if __name__=='__main__':stress()
