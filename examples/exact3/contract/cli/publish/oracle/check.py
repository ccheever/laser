from join import source
from decisions import surface_rows,shape
from fixtures import stage
import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target/'cli-publish'
work.mkdir(exist_ok=True,parents=True)
fixtures = target.parent/'publish-fixtures'
fixtures.mkdir(exist_ok=True)
env['TMPDIR'] = str(fixtures)
if sys.platform=='darwin':
    # ld64.lld rejects the arm64e.x1 targets in recent SDK stubs.
    env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
tree = work/'tree'
laser = env['LASER']
results = {'compiler_pin': env['K_PIN'], 'exact3_pin':env['EXACT3_PIN'],
           'rustc_version':subprocess.check_output(['rustc','--version'],text=True).strip(),
           'host':platform.platform(), 'rungs':{'1':[], '2':[], '3':[]}, 'failed_steps':[]}

def clean(s):
    for a,b in [(work,'$WORK'),(rust,'$RUST_TREE'),(root,'$GROUP'),(root.parent,'$GROUP/..'),(laser,'$LASER'),(target,'$CARGO_TARGET_DIR')]:
        s=s.replace(str(a),b)
    return s

def run(rung,name,args,cwd=work,negative=False):
    print(name,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    s=p.stdout
    (work/(name+'.log')).write_text(s)
    item=dict(name=name,command=clean(shlex.join(list(map(str,args)))),cwd=clean(str(cwd)),exit=p.returncode)
    results['rungs'][str(rung)].append(item)
    if m:=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',s):
        item.update(approved=int(m[1]),total=int(m[2]),residual=int(m[3]))
    if m:=re.search(r'LEAN (\d+)/(\d+)',s):
        item.update(approved=int(m[1]),total=int(m[2]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'(\d+)/(\d+) passed \(Native',s):
        item.update(passed=int(m[1]),tests=int(m[2]))
    ok=p.returncode==0
    if negative:
        ok=not ok and 'FAIL test_cli_' in s
        item['refused']=ok
    if not ok:
        results['failed_steps'].append(name)
        item['error']=clean(s[-2000:])
        raise RuntimeError(item['error'])
    return s

def harvest():
    run(2,'stock',['python3',root.parent/'oracle/adapter/integrate.py','stock'])
    ex=tree/'contract/cli/examples'
    ex.mkdir(exist_ok=True)
    shutil.copyfile(root/'oracle/harvest.rs',ex/'harvest.rs')
    src=(rust/'contract/cli/src/surface.rs').read_text()
    orders=re.findall(r'\[("logic/[^\]]+)\]',src)
    assert len(orders)==2
    rows=['vec!['+','.join('('+file+',110,0)' for file in order.split(', '))+',("logic/z.rs",120,0)]' for order in orders]
    (ex/'cases').mkdir(exist_ok=True)
    for name in ('surfaces.rs','publication.rs','reach.rs'): shutil.copyfile(root/'oracle'/name,ex/'cases'/name)
    shutil.copyfile(root/'oracle/adapter/plan.rs',ex/'cases/plan_loan.rs')
    stage(rust/'contract/cli',ex/'cases')
    run(2,'cli',['cargo','build','--offline','--locked','-p','contract','--bin','contract'],tree)
    env['PUBLISH_CLI']=str(target/'debug/contract')
    (ex/'mtime.rs').unlink(missing_ok=True)
    (ex/'cases/mtime.rs').write_text('vec!['+','.join(rows)+']')
    s=run(2,'harvest',['cargo','run','--quiet','--locked','--offline','-p','contract','--example','harvest'],tree)
    vectors=''.join(line+'\n' for line in s.splitlines() if line.startswith('["'))
    assert vectors
    fixture=''.join(s+'\n' for s in vectors.splitlines() if json.loads(s)[0] in ('launch','plan','build'))
    vectors=''.join(s+'\n' for s in vectors.splitlines() if json.loads(s)[0] not in ('launch','plan','build'))
    f=root/'oracle/compiler_inputs.jsonl'
    assert f.read_text()==fixture and len(fixture.splitlines())==30
    results['compiler_inputs']=len(fixture.splitlines())
    path=root/'oracle/vectors.jsonl'
    (work/'observed.jsonl').write_text(vectors)
    assert path.read_text()==vectors, 'Rust answers changed'
    results['vectors']=len(vectors.splitlines())

def lit(text):
    return 'b"'+''.join('\\x%02x'%x for x in text.encode())+'"'

def replay():
    tests=[(root/'oracle/protocol.lsrk').read_text()]
    for i,line in enumerate((root/'oracle/vectors.jsonl').read_text().splitlines()):
        kind,*v=json.loads(line)
        if kind=='mtime':
            path,sec,ns,best,prior,sub,yes=v
            body=f'return cli_surface_newer_rust_than(path: {lit(path)}, sec: {sec}, ns: {ns}, best: {lit(best)}, prior: {prior}, sub: {sub})=={str(yes).lower()}'
        elif kind in ('args','keys'):
            doc,answer=v
            refusal=kind=='args' and 'Err' in answer
            want=(answer.get('Ok','') if kind=='args' else answer)
            size=max(len(doc.encode())*4+32,128)
            body=f'var tape: FixedArray[u32, {size}]=fixed_new()\n\tvar buf: FixedArray[u8, {size}]=fixed_new()\n\tvar dst: FixedArray[u8, {size}]=fixed_new()\n\t'
            body+=surface_rows(kind,doc,answer,size,lit)
            if kind=='args':
                body+=f'let n=cli_publish_json(s: {lit(doc)}, edit tape: tape.as_mut_slice(), edit dst: buf.as_mut_slice())\n\t'
                if refusal and not answer['Err'].startswith('expected surface'):
                    msg=answer['Err']
                    body+=f'if n!=-2: return false\n\tlet m=cli_publish_parse_error(s: {lit(doc)}, code: tape[0], cursor: tape[1], edit dst: dst.as_mut_slice())\n\treturn m=={len(msg.encode())} and dst.as_slice().eq_at(0,{lit(msg)})'
                else:
                    body+='if n<0: return false\n\tlet m=cli_surface_arguments(doc: buf.as_slice().take(as_u32(n)), edit dst: dst.as_mut_slice())\n\t'
                    body+=('return m==-2' if refusal else f'return m=={len(want.encode())} and dst.as_slice().eq_at(0,{lit(want)})')
            else:
                body+=f'let m=cli_surface_keys(s: {lit(doc)}, edit tape: tape.as_mut_slice(), edit dst: dst.as_mut_slice())\n\t'
                body+=f'return m=={len(want.encode())} and dst.as_slice().eq_at(0,{lit(want)})'
                if want=='{}': body+=' or m==0'
        elif kind=='name':
            k,idx,src,want=v
            body=f'var b: FixedArray[u8, 80]=fixed_new()\n\tlet n=cli_publish_name(kind: {k},index: {idx},name: {lit(src)},edit dst: b.as_mut_slice())\n\treturn n=={len(want)} and b.as_slice().eq_at(0,{lit(want)})'
        elif kind=='journal':
            bits,want=v
            name='/out/a"b'
            slot='.exact-publication-test-0'
            body=f'var b: FixedArray[u8, 256]=fixed_new()\n\tlet n=cli_publish_journal(index: 0,count: 1,row: {bits},path: {lit(name)},slot: {lit(slot)},edit dst: b.as_mut_slice())\n\treturn n=={len(want)} and b.as_slice().eq_at(0,{lit(want)})'
        elif kind=='owned':
            owner,rows,name,result=v
            body='var rows: FixedArray[u32, 2]=fixed_new()\n\trows[1]=4\n\t'
            body+=f'return cli_publish_owned(name: {lit(name)},owner: {str(owner).lower()},rows: rows.as_slice().take({len(rows)}))=={str(result).lower()}'
        elif kind=='slot':
            body=f'return cli_publish_slot_valid({lit(v[0])})=={str(v[1]).lower()}'
        elif kind=='install':
            body=f'return cli_publish_owner_first(refused: {str(v[0]).lower()},regular: {str(v[1]).lower()},size: {v[2]})'
        elif kind=='shape':
            src,literal,shaped,valid,used,want=v[:6]
            loan=bytes(v[-1])
            raw='b"'+''.join('\\x%02x'%b for b in loan)+'"'
            msg=v[-2]
            body=shape(v[:-1],lit)+'var detail: FixedArray[u8, 256]=fixed_new()\n\t'
            if want==3:
                limit=len(v[-3].encode())-1
                body+=f'if cli_surface_plan(s: {raw},edit detail: detail.as_mut_slice().take_mut({limit}),edit dst: msg.as_mut_slice())!=-1: return false\n\t'
            if msg:
                body+=f'if cli_surface_plan(s: {raw},edit detail: detail.as_mut_slice(),edit dst: msg.as_mut_slice().take_mut({len(msg.encode())-1}))!=-1: return false\n\t'
            body+=f'if cli_surface_plan(s: {raw},edit detail: detail.as_mut_slice(),edit dst: msg.as_mut_slice())!={len(msg.encode())} or not msg.as_slice().eq_at(0,{lit(msg)}): return false\n\t'
            body+=f'return cli_surface_shape(source: {lit(src)},literal: {str(literal).lower()},shaped: {str(shaped).lower()},valid: {str(valid).lower()},used: {str(used).lower()})=={want}'
        elif kind=='catalog':
            doc,ans,msg=v
            body=f'var ids: FixedArray[u32, {len(doc.encode())//32+1}]=fixed_new()\n\tlet code=cli_reach_catalog(doc: {lit(doc)},edit ids: ids.as_mut_slice())\n\t'
            if msg:
                body+=f'var dst: FixedArray[u8, 1024]=fixed_new()\n\treturn code=={ans} and cli_reach_catalog_error(code:,file: b"items.json",doc: {lit(doc)},edit dst: dst.as_mut_slice())=={len(msg.encode())} and dst.as_slice().eq_at(0,{lit(msg)})'
            else: body+='return code==0'
        elif kind=='face':
            name,desc,sig,face,kinds,want=v
            body='var info: FixedArray[u32, 2]=fixed_new()\n\tvar dst: FixedArray[u8, 256]=fixed_new()\n\t'
            body+=f'let n=cli_reach_face(name: {lit(name)},description: {lit(desc)},sig: {lit(sig)},face: {lit(face)},kinds: {lit(kinds)},edit info: info.as_mut_slice(),edit dst: dst.as_mut_slice())\n\t'
            if want.startswith('['):
                body+=f'return n=={len(want)} and dst.as_slice().eq_at(0,{lit(want)})'
            else:
                errors={'intents-tool':-3,'intents-door':-4,'intents-destroys-door':-5,'intents-web-description':-6,'intents-web-name':-7,
                        'type` may only':-8,'entity kind':-9,'only a string':-10,"a face's parameter":-11,'names parameter':-12,'returns':-13}
                code=next(n for k,n in errors.items() if k in want)
                body+=f'return n=={code} and cli_reach_error(code: n,name: {lit(name)},sig: {lit(sig)},face: {lit(face)},info: info.as_slice(),edit dst: dst.as_mut_slice())=={len(want.encode())} and dst.as_slice().eq_at(0,{lit(want)})'
        elif kind=='default':
            body=f'var buf: FixedArray[u8, {len(v[0])}]=fixed_new()\n\tif cli_surface_newer_rust(edit dst: buf.as_mut_slice())!={len(v[0])}: return false\n\treturn buf.as_slice().eq_at(0,{lit(v[0])})'
        else: raise ValueError(kind)
        tests.append(f'pub fn test_cli_publish_{kind}_{i}() -> bool:\n\t{body}\n')
    return '\n'.join(tests)

def build():
    run(1,'snapshot',['python3',root/'../../../base/refresh.py','vendor/base'],root)
    analysis=root/'../../../plan/analysis'
    for local in (root/'vendor/analysis').glob('*.lsrk'):
        ref=analysis/('vendor/plan' if local.stem=='types' else '.')/local.name
        assert ref.read_bytes()==local.read_bytes(),local
    code=source(root)
    declarations=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code,re.M)
    assert len(declarations)==len(set(declarations)), 'duplicate name in joined K'
    results['joined_declarations']=len(declarations)
    (work/'publisher.lsrk').write_text(code)
    run(1,'check_join',[laser,'check','publisher.lsrk'])
    run(1,'native',[laser,'build','publisher.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libpublisher.a'])
    tests=code+'\n'+replay()
    (work/'tests.lsrk').write_text(tests)
    print(run(2,'replay',[laser,'test','tests.lsrk'])[-240:])
    assert results['rungs']['2'][-1]['passed']==len(re.findall(r'^pub fn test_cli_publish_',tests,re.M))
    assert results['rungs']['1'][-1]['approved']>0
    (work/'fault.lsrk').write_text(tests.replace('return sec>prior','return sec<prior'))
    run(2,'reverse_time',[laser,'test','fault.lsrk'],negative=True)
    suffix=tests.replace('name.len==10 and name.eq_at(0,b"Cargo.toml")',
                         'name.len>=10 and name.eq_at(name.len-10,b"Cargo.toml")')
    assert suffix!=tests
    (work/'suffix.lsrk').write_text(suffix)
    output=run(2,'cargo_suffix',[laser,'test','suffix.lsrk'],negative=True)
    assert 'FAIL test_cli_publish_whole_cargo' in output
    shifted=tests.replace('\n\t\t\tcol=0\n','\n\t\t\tcol=1\n')
    assert shifted!=tests
    (work/'column.lsrk').write_text(shifted)
    output=run(2,'shift_column',[laser,'test','column.lsrk'],negative=True)
    assert 'FAIL test_cli_publish_args_' in output

def wasm():
    s=(work/'tests.lsrk').read_text()
    names=re.findall(r'^pub fn (test_cli_publish_\w+)\(',s,re.M)
    (work/'wasm_cases.lsrk').write_text(s.replace('pub fn test_cli_publish_','@export_abi\npub fn test_cli_publish_'))
    exports=[arg for name in names for arg in ['--wasm-export','laser_'+name]]
    run(1,'wasm_build',[laser,'build','wasm_cases.lsrk','--release','--lean','--target=wasm32',*exports,'-o','publisher.wasm'])
    item=results['rungs']['1'][-1]
    item['command']=item['command'].split(' --wasm-export')[0]+' $EXPORTED_TESTS -o publisher.wasm'
    item['exported_tests']=len(names)
    m=re.search(r'LEAN (\d+)/(\d+)',(work/'wasm_build.log').read_text())
    if m: item.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    s=run(2,'wasm_run',['node',root/'oracle/wasm.js','publisher.wasm'])
    assert int(s.split()[-1])==len(names)
    results['rungs']['2'][-1]['passed']=len(names)

def sweep():
    ex=tree/'contract/cli/examples'
    shutil.copyfile(root/'oracle/sweep.rs',ex/'sweep.rs')
    shutil.copyfile(work/'abi/publisher.rs',ex/'cases/abi.rs')
    run(2,'sweep_build',['cargo','rustc','--offline','--locked','-p','contract','--example','sweep','--','-C','opt-level=3','-L','native='+str(work),'-l','static=publisher'],tree)
    text=run(2,'sweep',[target/'debug/examples/sweep'])
    print(text)
    counts=json.loads(re.search(r'sweep (\[.*?\])',text)[1])
    assert min(counts)>=1000000
    results['rungs']['2'][-1].update(seed='3f17a29d',counts=dict(zip(('arguments','keys','slots','mtime','argument_rows','key_rows'),counts)),output=text.strip())

def bench():
    import resource
    shutil.copyfile(root/'oracle/bench.rs',work/'bench.rs')
    subprocess.run(['rustc','--edition=2024','-O','bench.rs','-L','native=.','-l','static=publisher','-o','bench'],cwd=work,check=True)
    print('newest-source, 1000000 comparisons: rust_ns k_ns selected')
    p=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0
    lines=p.stdout.read()
    print(lines)
    report=dict(host=platform.platform(),compiler_pin=env['K_PIN'],workload='newest-source',
                comparisons=1000000,columns=['rust_ns','k_ns','selected'],
                paired=[list(map(int,s.split())) for s in lines.splitlines()],
                combined_peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    print('paired process peak RSS (bytes)', report['combined_peak_rss_bytes'])
    (root/'baseline.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    if sys.argv[1:]==['bench']:
        build()
        bench()
        sys.exit()
    try:
        from concurrent.futures import ThreadPoolExecutor
        from adapter.suite import suites
        from audit import audit,stage_shared
        if sys.argv[1:] not in ([],['--strict']): raise SystemExit('usage: check.sh [bench | --strict]')
        version=re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
        assert results['rustc_version'].split()[1]==version
        harvest()
        build()
        stage_shared(root,work)
        from seams import build as build_seams
        build_seams(root,work,laser,run,results)
        from store import build as build_store
        build_store(root,work,laser,run,results)
        sweep()
        from generated import generated
        from bypass import bypass
        generated(root,tree,rust,work,target,run,results)
        bypass(root,work,run,results)
        wasm()
        with ThreadPoolExecutor(max_workers=1) as pool:
            mutations=pool.submit(audit,root,work,results,clean)
            suites(root,work,tree,rust,run,results,clean)
            mutations.result()
        if results['failed_steps']: raise SystemExit(1)
        if results['integration_red']:
            print('Differential checks passed. Full Cargo suites remain red. No rung 3 credit.')
            if sys.argv[1:]==['--strict']: raise SystemExit(2)
    except Exception as e:
        results['failed_steps'].append(clean(str(e)))
        raise
    finally:
        (root/'evidence.json').write_text(json.dumps(results,indent=2)+'\n')
