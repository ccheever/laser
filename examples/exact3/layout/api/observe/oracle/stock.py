from work import *

def stock():
    w=workspace('stock')
    cmd=['cargo','build','--offline','--locked','-p','exact-layout','--message-format=json']
    log=run(*cmd,cwd=w,env=dict(os.environ,CARGO_TARGET_DIR=str(OUT/'build-stock')))
    artifacts=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    artifacts=[x for x in artifacts if x.get('reason')=='compiler-artifact']
    libs=[Path(f) for item in artifacts if item['target']['name']=='exact_layout'
          for f in item.get('filenames',[]) if f.endswith('.rlib')]
    lib,=libs
    paths={Path(f).parent for item in artifacts
           for f in item.get('filenames',[]) if f.endswith('.rlib')}
    run('rustc','--edition=2024',ROOT/'oracle/public.rs','--extern',f'exact_layout={lib}',
        *(f'-Ldependency={p}' for p in sorted(paths)),'-o','public')
    answer=run(OUT/'public').encode()
    assert (ROOT/'oracle/state0.bin').read_bytes().endswith(len(answer).to_bytes(4,'little')+answer)
    return dict(command=' '.join(cmd),public_state_bytes=len(answer),absent_child=True,
                suites=[suite(w,p) for p in ['exact-layout','exact-layout-grid']])
if __name__=='__main__':print(stock())
