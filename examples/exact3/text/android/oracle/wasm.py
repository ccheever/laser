from pathlib import Path
import source,fixtures,subprocess,os

def compile_wasm(out,laser,code,release):
    src=out/'trace.lsrk'
    src.write_text(source.checks(code)+source.private(source.join('oracle/recovery'))+source.join('oracle/audit')+'\n@export_abi\npub '+Path('oracle/sessions.lsrk').read_text())
    args=[laser,'build',src,'--target=wasm32','--lean','-o',out/'trace.wasm']
    if release: args.append('--release')
    return subprocess.check_output(args,text=True)

def command(out):
    streams=[]
    for i,data in enumerate(fixtures.streams()):
        path=out/f'stream{i}'
        path.write_bytes(data)
        streams.append(path)
    return ['node','oracle/wasm.mjs',out,*streams]

def build(out,laser,release=True):
    log=compile_wasm(out,laser,source.owner(),release)
    args=command(out)
    n=int(subprocess.check_output(args,text=True))
    assert n==len(args)-3 and n
    return n,log

if __name__=='__main__':
    print(build(Path(os.environ['TMPDIR']),os.environ['LASER'],False))
