"""Compile one discarded-call variant per generated entry, in a private Rust tree.

Each variant prepends a call to the original operation. On success the stock
Rust implementation produces the entire answer. This is a compiler data-flow
test. The synthetic argument windows never run and are not oracle inputs.
"""
from pathlib import Path
import json, os, re, shutil, subprocess, sys
from adapter.flow import inspect, read_calls

here=Path(__file__).resolve().parent

def schedule(abi):
    sites={}
    for line in (here/'stock-sites').read_text().splitlines():
        if not line or line.startswith('#'): continue
        path,num,*entries=line.split()
        for entry in entries:
            name='g2_'+entry
            assert name not in sites,name
            sites[name]=(path,int(num))
    calls={}
    for name,params in re.findall(r'^pub fn (g2_\w+)\((.*?)\) -> Result<',abi,re.M):
        args=[]
        for param in params.split(', '):
            if not param: continue
            typ=param.split(': ')[1]
            if typ.startswith('&mut '): args.append('&mut []')
            elif typ.startswith('&['): args.append('&[]')
            elif typ.startswith('&'): args.append('&Default::default()')
            else: args.append('Default::default()')
        calls[name]=f'let _ = kcontrol::{name}({", ".join(args)}).unwrap();'
    assert calls and sites.keys()==calls.keys(),sites.keys()^calls.keys()
    return [(name,*sites[name],call) for name,call in calls.items()]

def dependencies(game,root):
    cmd=['cargo','build','--offline','--locked','--message-format=json','-p','exact-game-2d','--examples']
    result=subprocess.run(cmd,cwd=game,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    (root/'dependencies.log').write_text(result.stdout+result.stderr)
    result.check_returncode()
    paths={}
    for row in result.stdout.splitlines():
        if not row.startswith('{'): continue
        entry=json.loads(row)
        for path in entry.get('filenames',[]):
            # Some dev dependencies emit both a cdylib and an rlib. Only
            # the latter provides Rust metadata for --extern.
            if path.endswith('.rlib') or ('proc-macro' in entry['target']['kind'] and path.endswith(('.so','.dylib','.dll'))):
                paths[entry['target']['name']]=path
    return paths

def wrappers(work,root,flags,abi):
    """Inspect the live page, constants and delivery paths outside the ordinary library."""
    crate=work/'overlay/game/2d'
    library=crate/'src/lib.rs'
    native=re.search(r'extern crate (g2_[0-9a-f]+) as g2;',library.read_text())[1]
    rlib=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'g2-ffi'/f'lib{native}.rlib'
    exports=set(re.findall(r'^pub fn (g2_\w+)\(',abi,re.M))
    primary=(work/'overlay.mir').read_text()
    positive=inspect(primary,abi)
    seen=set(read_calls(primary,exports))
    counts={}
    sources=[library,here/'adapter/constants.rs',*sorted((crate/'examples').glob('*.rs'))]
    for source in sources:
        if source.stem=='text_layout_hash_wasm':
            # Unchanged export delegates to the overlaid library's text_layout_digest.
            assert 'exact_game_2d::text_layout_digest()' in source.read_text()
            continue
        opts=['--extern',('k' if source.stem=='constants' else native)+'='+str(rlib)]
        if source==library: opts+=['--cfg','exact_2d_delivery_refusals']
        if source.stem=='particles_wasm': opts+=['--cfg','exact_particles_arrival','--cfg','exact_particles_report']
        with (root/'live.log').open('a') as log:
            subprocess.run(flags+opts+[str(source)],cwd=root,stderr=log,check=True,
                           env=dict(os.environ,CARGO_PKG_NAME="exact-game-2d"))
        calls=read_calls((root/'out.mir').read_text(),exports)
        if source==library:
            assert {'g2_delivery_count','g2_refuse'}<=set(calls)
        else:
            body=source.read_text()
            if source.stem=='particles_wasm': body+=(crate/'src/g2_arrivals.rs').read_text()
            assert calls and set(calls)==set(re.findall(r'k::(g2_\w+)\(',body)),source
        seen.update(calls)
        counts[source.name]=len(calls)
    # Five helpers called by K and the standalone hash test.
    internal={'g2_parallax_check','g2_encode_y','g2_format','g2_size_valid','g2_flat_size'}
    assert exports-seen==internal|{'g2_text_layout_hash'},exports-seen
    return dict(ordinary=positive,additional_sites=counts,bindings=len(seen))

def check(work):
    stock=Path(os.environ['RUST_TREE']).resolve()/'game/2d'
    abi=(work/'abi/g2.rs').read_text()
    variants=schedule(abi)
    root=work/'fallback'
    root.mkdir()
    crate=root/'2d'
    shutil.copytree(stock,crate)
    deps=dependencies(stock.parent,root)
    flags=['rustc','--edition=2021','--crate-type=lib','-Copt-level=0','--emit=mir=out.mir',
           '--extern','kcontrol='+str(work/'libg2_native.rlib')]
    flags+=['-Ldependency='+d for d in sorted({str(Path(p).parent) for p in deps.values()})]
    manifest=(stock/'Cargo.toml').read_text()
    for dep in ['exact_game_2d']+re.findall(r'^([\w-]+)\.workspace = true',manifest.split('[dependencies]')[1],re.M):
        lib=dep.replace('-','_')
        flags+=['--extern',lib+'='+deps[lib]]
    live=wrappers(work,root,flags,abi)
    rejected={}
    for name,path,num,call in variants:
        original=(stock/path).read_text()
        lines=original.splitlines(keepends=True)
        assert 'fn ' in lines[num-1],(path,num)
        start=sum(map(len,lines[:num-1]))
        point=original.index('{',start)+1
        dest=crate/path
        if path.startswith('src/'): target='src/lib.rs'
        elif path.startswith('tests/'): target='examples/particles_wasm.rs'
        else: target=path
        settings=[]
        if name in ('g2_refuse','g2_delivery_count'): settings=['--cfg','exact_2d_delivery_refusals']
        if path.startswith('tests/'): settings=['--cfg','exact_particles_arrival']
        command=flags+settings+[str(crate/target)]
        dest.write_text(original[:point]+'\n    '+call+'\n'+original[point:])
        try:
            with (root/'rustc.log').open('w') as log:
                subprocess.run(command,cwd=root,stderr=log,check=True,
                               env=dict(os.environ,CARGO_PKG_NAME="exact-game-2d"))
            try:
                inspect((root/'out.mir').read_text(),abi)
            except AssertionError as error:
                detail=error.args[0]
                assert detail[0]=='discarded K answer' and detail[2]==name,(name,detail)
                rejected[name]=[path,num]
                if len(rejected)%25==0: print('Refused',len(rejected),name,flush=True)
            else:
                raise AssertionError(('stock answer accepted',name))
        finally:
            dest.write_text(original)
    assert len(rejected)==len(variants)
    print('Stock answer substitutions refused',len(rejected),'of',len(variants),flush=True)
    return dict(entries=len(variants),refused=rejected,live=live)

if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    path=work/'evidence.json'
    positive=work/'positive.json'
    path.rename(positive)
    data=json.loads(positive.read_text())
    result=check(work)
    assert data['rungs']['3']['result_flow']==result['live']['ordinary']
    assert data['rungs']['3']['bypass_entries']==result['entries']
    data['stock_fallbacks']=result
    path.write_text(json.dumps(data,indent=2)+'\n')
