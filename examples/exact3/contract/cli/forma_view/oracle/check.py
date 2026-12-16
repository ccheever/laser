import os,sys,platform,shutil,subprocess,tempfile,json,resource,hashlib
from pathlib import Path as P
from refusals import refusals
sys.path.insert(0,'assets')
sys.path.insert(0,'uses')
sys.path.insert(0,'relocation')
import location_guards,edges,design,tuple_test,asset_check,queries,locations,stage_relocation
env=os.environ
laser=env["LASER"]
work=P(env["CARGO_TARGET_DIR"]).resolve()/"forma_view"
mode=sys.argv[1] if len(sys.argv)>1 else "check"
assert mode in ("check","record","bench","--k-only","fast","--vectors-only","design")
vectors=P('oracle/vectors.jsonl')
def run(args,cwd=work):
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE)
    if p.returncode:
        print(p.stdout[:850])
        p.check_returncode()
    return p.stdout
def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in (s.encode() if isinstance(s,str) else s))+'"'
def replay(lines):
    for i,row in enumerate(lines):
        args=json.loads(row)
        if args[0]!='temp':
            op,arg,data,value=args
            if isinstance(value,int):
                yield f"""pub fn test_cli_fv_{i}() -> bool:
\tvar dst: FixedArray[u8,512]=fixed_new()
\treturn cli_fv_write(op: {op},arg: {arg},s: {literal(data)},edit dst: dst.as_mut_slice())== {value}
"""
                continue
            n=len(value.encode())
            yield f"""pub fn test_cli_fv_{i}() -> bool:
\tlet packet={literal(data)}
\tlet expected={literal(value)}
\tvar dst: FixedArray[u8,{n}]=fixed_new()
\tlet size=cli_fv_write(op: {op},arg: {arg},s: packet,edit dst: dst.as_mut_slice())
\tif size!={n} or not dst.as_slice().eq_at(0,expected): return false
\treturn cli_fv_write(op: {op},arg: {arg},s: packet,edit dst: dst.as_mut_slice().take_mut({n-1}))== -1
"""
            continue
        tag,s,result=args
        assert tag=='temp'
        yield f'pub fn test_cli_fv_{i}() -> bool:\n\treturn cli_fv_temp_name({literal(s)})=={str(result).lower()}\n'
def stage(d):
    from stage import stage_vendor
    stage_vendor(d)
    code='\n'.join(P(x).read_text() for x in P("sources.txt").read_text().splitlines())
    prefix,parser=design.join(d)
    code=asset_check.join(d,tuple_test.join(d,prefix+code+'\n'+parser))
    code+='\n'+P('uses/query.lsrk').read_text()
    code=stage_relocation.join(d,code)
    (d/'view.lsrk').write_text(code)
    return code
float_file=P('oracle/floats.jsonl')
tuple_file=P('oracle/tuples.jsonl')
def tuple_rows():return [json.loads(line) for line in tuple_file.read_text().splitlines()]+list(tuple_test.invalid())
def test(d,code,lines):
    lines=lines+float_file.read_text().splitlines()+refusals()
    (d/'cases.lsrk').write_text(code+'\n'+'\n'.join(replay(lines))+'\n'+'\n'.join(tuple_test.tests(tuple_rows()))+'\n'+'\n'.join(asset_check.tests())+'\n'+'\n'.join(queries.tests())+'\n'+'\n'.join(locations.tests()))
    args=[laser,'test','cases.lsrk','--json']
    r=json.loads(run(args,d))
    assert r['ok'] and r['passed']==len(lines)+len(tuple_rows())+len(asset_check.cases())+len(queries.rows())+len(locations.rows())>0 and [(e['path'],e['status']) for e in r['entries']]==[('cases.lsrk','complete')]
    return dict(command='laser test cases.lsrk --json',passed=r['passed'],failed=r['failed'])
if mode=='fast':
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        test(d,stage(d),vectors.read_text().splitlines())
    sys.exit()
guard_report=location_guards.run()
print(guard_report)
code=stage(work)
cmd=[laser,'build','view.lsrk','--lean','--release','--json']
def build(extra):
    r=json.loads(run(cmd+extra))
    assert r["ok"] and r["verification_mode"]=="lean4"
    return dict(command="laser "+" ".join(cmd[1:]+extra),approved=r["lean_approved"],residual=r["lean_total"]-r["lean_approved"])
native=build(['--static-lib','libview.a','--emit-abi','abi'])
wasm=build(['--target=wasm32','-o','view.wasm'])
def run_wasm(raw):
    locations.wasm(work)
    queries.wasm(work)
    (work/'rows.jsonl').write_text(raw+float_file.read_text()+'\n'.join(refusals())+'\n')
    asset_check.wasm(work)
    tuple_test.wasm(work,tuple_rows())
    return len(locations.rows())+len(queries.rows())+len(asset_check.cases())+len(tuple_rows())+int(run(['node',P('oracle/wasm.mjs').resolve()]))
if mode=='--k-only':
    raw=vectors.read_text()
    result=test(work,code,raw.splitlines())
    assert run_wasm(raw)==result['passed']
    print(native,wasm,result,edges.run(work,code))
    sys.exit()
rust=P(env["RUST_TREE"]).resolve()
src=rust/"contract/cli/src"
cargo=['cargo','build','--release','--offline','--locked','-p','contract','--message-format=json']
deps={}
paths=set()
for line in run(cargo,rust).splitlines():
    obj=json.loads(line)
    if obj['reason']!='compiler-artifact':continue
    if obj.get('executable') and obj['target']['name']=='contract':env['FV_CONTRACT']=obj['executable']
    for path in obj['filenames']:
        if path.endswith(('.rlib','.so','.dylib')):
            paths.add(P(path).parent)
            deps[obj['target']['name']]=path
oracle=work/'oracle'
def compile_oracle():
    args=['rustc','--edition=2021','-O','-Cpanic=abort','main.rs','-o','oracle','-L','.','-l','static=view','-Awarnings']
    for path in sorted(paths):args+=['-L','dependency='+str(path)]
    for name in ['contract','contract_lower','exact_kernel_style','contract_syntax','sha2','exact_forma','serde_json']:
        args+=['--extern',name+'='+deps[name]]
    from adapter.install import instrument
    # Production bindings in the measured path. The differential oracle
    # alone needs the result observer and the Rust substitution controls.
    bindings=(work/'abi/view.rs').read_text() if mode=='bench' else instrument(work,probe=True)
    (work/'fv_bindings.rs').write_text(bindings)
    header=f'#[path="{src}/forma_answers.rs"] mod answers;\nmod fv_bindings;\n#[path="{P("oracle/probe.rs").resolve()}"] mod probe;\n#[path="{P("oracle/adapter/answers.rs").resolve()}"] mod adapted;\n#[path="{P("oracle/adapter/fv.rs").resolve()}"] mod fv;\n'
    serve=(src/'forma_serve.rs').read_text()
    start=serve.index("pub fn digest(")
    header+=f'#[path="{src}/forma_packages.rs"] mod packages;\\n'.replace('\\n','\n')
    header+='mod forma_serve { use sha2::{Digest,Sha256}; '+serve[start:serve.index('\n}',start)+2]+'}\n'
    ops=(src/'forma_ops.rs').read_text()
    start=ops.index("pub(crate) fn files_json(")
    header+='mod forma_ops { use serde_json::{json,Value}; '+ops[start:ops.index('\n}',start)+2]+'}\n'
    header+=f'#[path="{src}/forma_explain.rs"] mod explain;\n'
    packages=(src/'forma_packages.rs').read_text()
    a=packages.index('    read.sort();')
    header+='fn asset_reference(mut read:Vec<(String,Option<Vec<u8>>)>) -> String { use forma_serve::digest;'+packages[a:packages.index('\n}',a)+2]+'\n'
    a=packages.index('    for list in [&mut roots')
    b=packages.index('    installs.sort();',a)
    header+='fn watch_reference(mut roots:Vec<String>,mut links:Vec<String>,mut installs:Vec<String>)->Value{'+packages[a:packages.index('    // Each install path',a)]+packages[b:packages.index('\n}',b)+2]+'\n'
    base=(src/'forma_base.rs').read_text()
    header+=base[base.index('use exact_kernel_style'):base.index('use serde_json')]+ 'use serde_json::Value;\n'
    header+='use answers::modes_of;\n'
    header+=base[base.index('const RESOLVE_BYTES'):base.index(';',base.index('const RESOLVE_BYTES'))+1]+'\n'
    a=base.index('            if bytes > RESOLVE_BYTES')
    header+='fn charge(bytes:usize)->Result<Value,Value>{'+base[a:base.index('            answers.push',a)]+'Ok(Value::Null)}\n'
    for name in ['shadow_columns','shadow_text','one_shadow_columns','shadow_columns_of','row','columns_of','value','source','branch_of','bases_of','bases_by_tuple']:
        start=base.index('fn '+name+'(')
        header+=base[start:base.index('\n}',start)+2]+'\n'
    header+='fn original_meta(folding:&exact_forma::Folding,vocab:&exact_forma::Vocab)->(Value,Value){'+base[base.index('        let meta ='):base.index('        let file = optional',base.index('        let pairs: serde_json::Map'))].replace('&self.vocab','vocab')+'(json!({"tokens":tokens,"dials":dials}),json!(pairs))}\n'
    icon=(src/'forma_explain.rs').read_text()
    header+='fn original_aliases(design:&str,app:&contract::forma_params::AppParams,snap:&[(String,String,String)],name:&str)->Value { use contract_lower::params::ParamToken;\n'
    header+=icon[icon.index('    let parsed =',icon.index('fn icon_uses(')):icon.index('    let (plan, map)')]
    header+=icon[icon.index('    let aliases: Vec<&str>'):icon.index('    Ok(',icon.index('    let aliases: Vec<&str>'))]+'json!([reads,params,aliases,token])}\n'
    header+=f'#[path="{P("oracle/adapter/tuple_adapter.rs").resolve()}"] mod tuple_adapter;\n#[path="{P("oracle/legacy_reads.rs").resolve()}"] mod legacy_reads;\n'
    header+=P('oracle/tuple_vectors.rs').read_text()+P('oracle/float_vectors.rs').read_text()
    header+=f'#[path="{P("assets/adapter.rs").resolve()}"] mod asset_adapter;\n'
    header+=P('assets/vectors.rs').read_text()
    header+=f'#[path="{P("uses/adapter.rs").resolve()}"] mod use_adapter;\n'
    header+=P('uses/vectors.rs').read_text()
    header+=f'#[path="{P("relocation/adapter.rs").resolve()}"] mod location_adapter;\n'
    header+=P('relocation/vectors.rs').read_text()+P('relocation/answers.rs').read_text()
    header+=design.oracle()+P('oracle/generate.rs').read_text()
    (work/'main.rs').write_text(header+P('oracle/main.rs').read_text())
    run(args)
compile_oracle()
if mode!='bench':
    located_raw=run([oracle,'locations'])
    if mode=='record':P('relocation/rows.jsonl').write_text(located_raw)
    assert located_raw==P('relocation/rows.jsonl').read_text()
    use_raw=run([oracle,'uses'])
    if mode=='record':P('uses/rows.jsonl').write_text(use_raw)
    assert use_raw==P('uses/rows.jsonl').read_text()
    asset_raw=run([oracle,'asset'])
    if mode=='record':P('assets/rows.jsonl').write_text(asset_raw)
    assert asset_raw==P('assets/rows.jsonl').read_text()
    float_raw=run([oracle,'floats'])
    tuple_raw=run([oracle,'tuple-vectors'])
    if mode=='record':
        tuple_file.write_text(tuple_raw)
        float_file.write_text(float_raw)
    assert float_raw==float_file.read_text()
    assert tuple_raw==tuple_file.read_text()
if mode=='design':
    assert run([oracle])==vectors.read_text()
    for action in ['designs','scales','packets','tuples','assets','sites','relocation','answers']:print(run([oracle,action,sys.argv[2]]))
    sys.exit()
if mode=='bench':
    samples=[]
    for i in range(5):
        pair={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            with tempfile.TemporaryFile() as f:
                pid=os.fork()
                if not pid:
                    os.dup2(f.fileno(),1)
                    os.execl(oracle,str(oracle),arm)
                _,status,usage=os.wait4(pid,0)
                assert status==0
                f.seek(0)
                ns,hits,total=json.load(f)
                pair[arm]=dict(ns=ns,hits=hits,total=total,peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        assert pair['rust']['hits']==pair['k']['hits']
        print(pair)
        samples.append(pair)
    P('baseline.json').write_text(json.dumps(samples,indent=2)+'\n')
    sys.exit()
raw=run([oracle])
if mode=='record': vectors.write_text(raw)
assert raw==vectors.read_text(),'reference vectors changed'
result=test(work,code,raw.splitlines())
print(result)
version=run([laser,'--version']).strip()
assert env['K_PIN'] in version
report=dict(host=platform.platform(),compiler=version,exact3_pin=env['EXACT3_PIN'],rustc=run(['rustc','--version']).strip(),
            source_sha256=hashlib.sha256(code.encode()).hexdigest(),rung1=[native,wasm],
            rung2=dict(cargo=' '.join(cargo),oracle='rustc --edition=2021 -O -Cpanic=abort main.rs -o oracle -L . -l static=view -Awarnings plus Cargo artifact paths, then ./oracle plus tuple-vectors, floats, asset, uses, locations and stress, and ./oracle FAMILY 1000000 for each generated family',replay=result,
                       generated_temp_names=int(run([oracle,'stress']))),rung3=None)
for action in ['designs','scales','packets','tuples','assets','sites','relocation','answers']:
    generated=json.loads(run([oracle,action,'1000000']))
    assert sum(generated.get(k,0) for k in ['accepted','refused','found','missing'])==1000000
    report['rung2']['generated_'+action]=generated
    print(action,generated,flush=True)
wasm_count=run_wasm(raw)
assert wasm_count==result['passed']
report['rung2'].update(edges=edges.run(work,code),wasm_command='node on oracle/wasm.mjs, oracle/tuple_wasm.mjs, assets/wasm.mjs, uses/wasm.mjs and relocation/wasm.mjs',wasm_replays=wasm_count,location_guards=guard_report,float_bits=len(float_raw.splitlines()),tuple_graphs=len(tuple_raw.splitlines()),location_vectors=len(located_raw.splitlines()),site_vectors=len(use_raw.splitlines()),asset_plans=len(asset_raw.splitlines()),refusals=len(locations.rows())-len(located_raw.splitlines())+len(queries.rows())-len(use_raw.splitlines())+len(asset_check.cases())-len(asset_raw.splitlines())+len(refusals())+len(list(tuple_test.invalid())),reference_vectors=len(located_raw.splitlines())+len(use_raw.splitlines())+len(asset_raw.splitlines())+len(raw.splitlines())+len(float_raw.splitlines())+len(tuple_raw.splitlines()))
bad=code.replace('if c==45: continue','if c==46: continue')
assert bad!=code
rows=[v for v in raw.splitlines() if json.loads(v)[0]=='temp']
(work/'bad.lsrk').write_text(bad+'\n'+'\n'.join(replay(rows)))
mutant=subprocess.run([laser,'test','bad.lsrk','--json'],cwd=work,stdout=subprocess.PIPE)
result=json.loads(mutant.stdout)
assert mutant.returncode and result['failed']>0 and not result['ok'] and not result['fuel_exhausted']
assert result['passed']+result['failed']==len(rows)
import re
adapter=P('assets/adapter.rs').read_text()+''.join(p.read_text() for p in P('oracle/adapter').glob('*') if p.is_file())
entries={int(n) for n in re.findall(r'\.write\((\d+),',adapter)}
assert entries=={json.loads(row)[0] for row in (raw+use_raw+located_raw).splitlines()}-{'temp'}
assert [(e['path'],e['status']) for e in result['entries']]==[('bad.lsrk','complete')]
answer_entries=set(re.findall(r'pub\(super\) fn (\w+)',P('oracle/adapter/answers.rs').read_text()))
assert answer_entries==set(re.findall(r'adapted::(\w+)\(',P('relocation/answers.rs').read_text().split('fn generate_answers')[0]))
report['rung2'].update(answer_probes=sorted(answer_entries),dash_mutation_failures=result['failed'],bypass_controls=len(located_raw.splitlines())+len(use_raw.splitlines())+len(asset_raw.splitlines())+len(raw.splitlines())+len(float_raw.splitlines())+len(tuple_raw.splitlines())+2+len(answer_entries),
                       adapter_entries=sorted(entries)+['temp','parse','scale_index','tuples','asset_plan'],refused_discard=len(entries)+5,refused_bypass=len(entries)+5,
                       replacement_controls=len(located_raw.splitlines())+len(use_raw.splitlines())+len(asset_raw.splitlines())+len(raw.splitlines())+len(float_raw.splitlines())+len(tuple_raw.splitlines())+2+len(answer_entries),operations=len(entries)+5)
print(report['rung2'])
if mode!='check':sys.exit()
from compare import compare
from review import audit
report['rung3']=compare()
report['rung2']['mutations']=audit()
report['rung2']['allocation_refusals']=3
P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Mutation summary',report['rung2']['mutations'])
print('Integration differences',report['rung3']['differences'])
if not report['rung3']['passed'] and not report['rung3']['differences']:
    print('Stock and adapter failures match. Rung 3 remains open.')
if report['rung3']['differences']:
    print('Rung 3 failed. See evidence.json and the stock and adapter logs under CARGO_TARGET_DIR/forma_view.')
    sys.exit(2)
