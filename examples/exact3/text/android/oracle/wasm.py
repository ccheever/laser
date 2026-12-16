from pathlib import Path
import source,fixtures,subprocess,os

def compile_wasm(out,laser,code,release,witnesses=False):
    src=out/'trace.lsrk'
    checks=source.checks
    audit=source.join('oracle/audit')
    if 'fn page_' in code:
        checks=source.page_checks
        extra=''.join(f'\tif not ta_{name}(): return {i+13}\n' for i,name in enumerate(['page_indices','page_runs','page_keys','page_limits','index_limits']))
        if witnesses or release:
            extra+='\tif not test_ta_seams(): return 18\n'
            audit=source.private(source.join('oracle/seams'))+audit
        audit=audit.replace('\treturn 0',extra+'\treturn 0')
    src.write_text(checks(code)+source.private(source.join('oracle/recovery'))+audit+'\n@export_abi\npub '+Path('oracle/sessions.lsrk').read_text())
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

def build(out,laser,release=True,paged=True):
    log=compile_wasm(out,laser,source.native_owner() if paged else source.owner(),release)
    args=command(out)
    n=int(subprocess.check_output(args,text=True))
    assert n==len(args)-3 and n
    return n,log

if __name__=='__main__':
    import sys
    print(build(Path(os.environ['TMPDIR']),os.environ['LASER'],False,'pages' in sys.argv))
