"""Independent group differential. Integration runs once for the combined production join."""
import hashlib, json, os, platform, re, subprocess, sys, tempfile
from pathlib import Path
from test_report import OPTIONS, validate as check_report
from providers import pose_math,receipts,key_data
from join import sources,linked_source

def source(group):
    root=group.parent
    pieces=[(root/'types.lsrk').read_text()]
    if group.name=='passes':pieces.extend([pose_math(),receipts(True)])
    if group.name=='arrival':
        from providers import index_data
        pieces.extend([index_data(),(root/'producer/sync.lsrk').read_text()])
    if group.name=='records':
        from providers import index_data
        pieces.extend([index_data(),pose_math(True,True)])
    if group.name=='producer':
        from providers import gpu_rows
        pieces.extend(linked_source(p) for p in sources(root/'shared'))
        pieces.extend([gpu_rows(),receipts(True)])
    if group.name=='device':
        from providers import index_data
        pieces.extend([index_data(),(root/'storage/index.lsrk').read_text(),
                       (root/'shared/contracts/attachments.lsrk').read_text()])
    if group.name=='assets':
        from providers import gpu_rows
        pieces.append(gpu_rows())
    if group.name=='spatial':
        pieces.extend([pose_math(True),(root/'storage/endpoints.lsrk').read_text()])
    if group.name=='keys':pieces.extend([receipts(True),key_data()])
    if group.name=='values':
        pieces.extend([receipts(True),pose_math(),(root/'schedule/projection.lsrk').read_text(),(root/'storage/endpoints.lsrk').read_text()])
    pieces.extend(p.read_text() for p in sources(group))
    return re.sub(r'^from .*','', '\n'.join(pieces), flags=re.M)

def wasm(run,laser,root):
    run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    return int(run('node',root/'oracle/schedule/wasm.js'))

def main(mode):
    group=Path.cwd()
    root=group.parent
    oracle=group/'oracle'
    rust=Path(os.environ['RUST_TREE']).resolve()
    target=Path(os.environ['CARGO_TARGET_DIR'])
    target.mkdir(exist_ok=True,parents=True)
    work=Path(tempfile.mkdtemp(prefix=group.name+'.',dir=target))
    os.environ['TMPDIR']=str(work)
    print('Logs in',work,flush=True)
    laser=os.environ['LASER']
    commands=[]
    def run(*args,cwd=work):
        cmd=list(map(str,args))
        p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/f'log{len(commands)}').write_text(p.stdout)
        short=' '.join(cmd).replace(str(work),'$work').replace(str(root),'$root').replace(str(rust),'$RUST_TREE').replace(laser,'$LASER')
        commands.append(dict(command=short.split(' -Ldependency')[0],exit=p.returncode))
        if p.returncode:
            raise SystemExit(short[:180]+'\n'+p.stdout[-1600:])
        return p.stdout
    src=source(group)
    (work/'unit.lsrk').write_text(src)
    lean={}
    for t in ['native64','wasm32']:
        r=json.loads(run(laser,'verify','unit.lsrk','--lean','--json','--target='+t))
        assert r['ok'] and r['lean_certify_ok']
        lean[t]={k:r[k] for k in ('verified_fns','lean_total_sites','lean_approved_sites')}
        lean[t]['residual_sites']=len(r['lean_residuals'])
    if mode=='build':return
    game=rust/'game'
    artifacts=run('cargo','build','--message-format=json','--offline','--locked',*(['--release'] if group.name!='keys' or mode in ('bench','generated') else []),'-p','exact-game-render-core',cwd=game)
    libs={json.loads(s)['target']['name']:f for s in artifacts.splitlines() if s.startswith('{')
          for f in json.loads(s).get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))}
    names=['exact_game_store','exact_game_core','exact_game_render_core','exact_gpu_device','exact_gpu_manifest']
    flags=['-Ldependency='+d for d in sorted({str(Path(f).parent) for s in artifacts.splitlines() if s.startswith("{") for f in json.loads(s).get("filenames",[])})]
    for name in names:
        flags+=['--extern',name+'='+libs[name]]
    if group.name=='spatial':
        folder=game/'render-core/src/spatial'
        os.environ['OUT_DIR']=str(work)
        if mode!='bench':flags+=['-C','debug-assertions=yes']
        for u in ['geometry','cell']:
            (work/(u+'.rs')).write_text((folder/(u+'.rs')).read_text()+'\n'+(oracle/(u+'_fields.rs')).read_text())
        sort=re.search(r'let sort = ([^;]+);',(folder/'store.rs').read_text())[1]
        (work/'original.rs').write_text('mod geometry; mod cell;\nfn rekey(row:Row,code:u32)->u64{'+sort+'}\n'
            'struct Row{record:Record} struct Record{sort:u64}\n')
    if (oracle/'original.py').exists():
        import runpy
        os.environ['OUT_DIR']=str(work)
        runpy.run_path(str(oracle/'original.py'))['prepare'](work,game/'render-core/src')
    if mode=='generated':
        run(laser,'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libunit.a')
        if group.name=='keys':
            fixture=(game/'render-core/tests/track_text.rs').read_text()
            constant=fixture[fixture.index('mod constant {'):fixture.index('/// What the shader')]
            untyped=fixture[fixture.index('let untyped = stringify!'):fixture.index('    let error = one_value')]
            (work/'tracks.rs').write_text(constant+'fn track_inputs()->[&\'static str;3]{'+untyped+
                '[constant::TEXT,untyped,exact_game_core::TRACK_WGSL]}')
            module=(game/'render-core/src/snippet.rs').read_text()
            (work/'tokens.rs').write_text(module[module.index('pub(crate) fn tokens('):])
        (work/'generated.rs').write_bytes((oracle/'generated.rs').read_bytes())
        run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,work/'generated.rs','-Lnative='+str(work),
            '-lstatic=unit','-o',work/'generated',cwd=game)
        result=json.loads(run('./generated'))
        print(result)
        names=['tables','tokens','namespaces','assembly','hashes'] if group.name=='keys' else (['splice'] if group.name=='producer' else ['indices'])
        assert min(result[k] for k in names)>=1000000
        return result
    if mode=='bench':
        import random,statistics
        run(laser,'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libunit.a')
        (work/'bench.rs').write_bytes((oracle/'bench.rs').read_bytes())
        run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,work/'bench.rs','-Lnative='+str(work),
            '-lstatic=unit','-o',work/'bench',cwd=game)
        samples=run('./bench')
        print(samples,end='')
        pairs=[row.split(',') for row in samples.splitlines()[1:]]
        for col in ([2,4] if len(pairs[0])==6 else [2]):
            ratios=[100*(int(r[3])/int(r[col])-1) for r in pairs]
            rng=random.Random(387)
            medians=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for i in range(10000))
            print(col,'paired median percent and bootstrap 95% interval',statistics.median(ratios),medians[250],medians[9750])
        return
    os.environ['RENDER_SRC']=str(game/'render-core/src')
    os.environ['OUT_DIR']=str(work)
    if group.name=='keys':
        module=(game/'render-core/src/snippet.rs').read_text()
        (work/'tokens.rs').write_text(module[module.index('pub(crate) fn tokens('):])
    if group.name=='values':
        srcdir=game/'render-core/src'
        pixel=(srcdir/'pixel.rs').read_text()
        names=re.findall(r'^    (\w+),$',(srcdir/'faults.rs').read_text(),re.M)
        (work/'tags.rs').write_text('&['+','.join('RenderFault::'+n+' as u32' for n in names)+']')
        test=(game/'render-core/tests/refusal_wire.rs').read_text()
        (work/'receipt.rs').write_text('{'+test.split('exact_tagged_arguments() {')[1].split('let mut bytes')[0]+'refusal}')
        producer=(srcdir/'producer.rs').read_text()
        enums=''.join(re.search('pub enum '+name+r' \{[^}]*\}',producer)[0]+'\n' for name in ['Role','Sampled'])
        (work/'original.rs').write_text(enums+f'#[path="{srcdir}/view.rs"] mod view; #[path="{srcdir}/refusal.rs"] mod actual;\n'+
            'mod producer {use exact_game_core::data::refusal::Fragment;\n'+
            '#[derive(Clone,Copy)] '+
            'pub struct PixelView {'+(srcdir/'producer.rs').read_text().split('pub struct PixelView {')[1].split('}')[0]+'}\n'+
            pixel[pixel.index('impl PixelView {'):pixel.index('#[derive(Clone, Copy)]\npub(crate) struct PixelConfig')]+'}\n')
    run('rustc','--edition=2021' ,'-O','-C','overflow-checks=yes',*flags,oracle/'reference.rs','-o',work/'reference',cwd=game)
    trace=run('./reference')
    if group.name=='keys':
        prelude=(work/'prelude').read_bytes()
        literal=''.join('\\x%02x'%b for b in prelude)
        committed=f'const RC_SHADER_BASE: Slice[u8]=b"{literal}"\n'
        assert (group/'prelude.lsrk').read_text()==committed
    if mode=='record': (oracle/'vectors.txt').write_text(trace)
    assert trace==(oracle/'vectors.txt').read_text(), 'oracle changed'
    from collections import defaultdict
    tables=defaultdict(list)
    for line in trace.splitlines():
        name,*data=line.split()
        tables[name].append(b''.join(int(i).to_bytes(4,'little') for i in data))
    suite='\n'+(oracle/'replay.lsrk').read_text()
    if group.name=='device':
        suite+='\n'+(oracle/'zero_test.lsrk').read_text()+'\n'+(oracle/'emission_test.lsrk').read_text()+'\n'+(oracle/'view_test.lsrk').read_text()+'\n'+(oracle/'resource_test.lsrk').read_text()+'\n'+(oracle/'multisample_test.lsrk').read_text()+'\n'+(oracle/'sample_mode_test.lsrk').read_text()+'\n'+(oracle/'name_test.lsrk').read_text()+'\n'+(oracle/'sampling_test.lsrk').read_text()
    for name,rows in tables.items():
        assert re.fullmatch('[a-z0-9_]+',name)
        if group.name!='values':
            suite+=f"""
pub fn rc_replay_{name}(v: Slice[u8]) -> bool:
\tfacets no_gc, fuel
\tvar at: u32=0
\twhile at<v.len:
\t\tlet n=v.read_u32_le(at)
\t\tif n<4 or n>v.len-at: return false
\t\tif not rc_case_{name}(v.tail(at+4).take(n-4)): return false
\t\tat+=n
\treturn true
"""
        for i in range(0,len(rows),96):
            blob=b''.join(rows[i:i+96])
            literal=''.join('\\x%02x'%x for x in blob)
            suite+=f'\npub fn test_rc_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn rc_replay_{name}(b"{literal}")\n'
    (work/'tests.lsrk').write_text(src+suite)
    print('Vectors', {k:len(v) for k,v in tables.items()}, flush=True)
    n=check_report(run(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
    assert n==wasm(run,laser,root)
    refused=[]
    if mode not in ('smoke','record'):
        for line in (oracle/'seeds.tsv').read_text().splitlines():
            name,a,b=line.split('\t')
            if group.name=='device':
                # A trailing newline distinguishes a block from a one-line guard.
                a,b=(part.replace(r'\n','\n') for part in (a,b))
            assert src.count(a)==1, (name,a)
            (work/'tests.lsrk').write_text(src.replace(a,b)+suite)
            try: wasm(run,laser,root)
            except SystemExit as e:
                if 'failed with status' not in str(e):raise
                refused.append(name)
            else:raise AssertionError(name)
        (work/'tests.lsrk').write_text(src+suite)
        assert refused
        report=dict(exact3=os.getenv('EXACT3_PIN') or (Path(os.environ['KPORT'])/'exact3-pin').read_text().strip(),
            compiler=os.getenv('K_PIN') or os.environ['LASER_PIN'],rustc=run('rustc','--version',cwd=game).strip(),
            host=platform.platform(), source_sha256=hashlib.sha256(src.encode()).hexdigest(), commands=commands,
            rungs={1:lean,2:dict(cases={k:len(v) for k,v in tables.items()},native_arms=3,tests=n,wasm=n,refused=refused)})
        if (oracle/'generated.rs').exists():
            report['rungs'][2]['generated']=main('generated')
        (group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        print(len(refused),'faults refused')
if __name__=='__main__':main(sys.argv[1])
