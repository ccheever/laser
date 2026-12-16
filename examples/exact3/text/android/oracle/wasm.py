from pathlib import Path
import source,fixtures,subprocess,os

def build(out,laser,release=True):
    src=out/'trace.lsrk'
    src.write_text(source.owner()+'\n@export_abi\npub '+Path('oracle/sessions.lsrk').read_text())
    args=[laser,'build',src,'--target=wasm32','--lean','-o',out/'trace.wasm']
    if release: args.append('--release')
    log=subprocess.check_output(args,text=True)
    streams=[]
    for i,data in enumerate(fixtures.streams()):
        path=out/f'stream{i}'
        path.write_bytes(data)
        streams.append(path)
    n=int(subprocess.check_output(['node','oracle/wasm.mjs',out,*streams],text=True))
    assert n==len(streams) and n
    return n,log

if __name__=='__main__':
    print(build(Path(os.environ['TMPDIR']),os.environ['LASER'],False))
