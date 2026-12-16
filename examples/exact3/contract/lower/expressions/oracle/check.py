"""Build the production join, replay Rust answers, and test scratch adapters."""
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys
from pathlib import Path

oracle=Path(__file__).resolve().parent
root=oracle.parent
sys.path.insert(0,str(root.parent/'oracle'))
from join import joined,library,import_records
sys.path.pop(0)
env=os.environ
work=Path(env['CARGO_TARGET_DIR']).resolve()/'lower_expressions'
if sys.argv[1:] in [['shapes'],['statements'],['tagged'],['assertions'],['static']]: work=work/'focused'
if sys.argv[1:]==['mutate']: work=work/'samples'
if sys.argv[1:]==['bench']: work=work/'benchmark'
if sys.argv[1:] in [['replay'],['k-only']]: work=work/sys.argv[1]
if sys.argv[1:]==['harvest']: work=work/'record'
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
laser=env['LASER']
# Some Darwin linkers cannot yet read the arm64e.x1 SDK stubs.
if sys.platform=='darwin' and not env.get('SDKROOT'):
    sdk=Path(subprocess.check_output(['xcrun','--show-sdk-path'],text=True).strip())
    if 'arm64e.x1' in (sdk/'usr/lib/libSystem.tbd').read_text():
        receipts=subprocess.check_output(['pkgutil','--pkgs'],text=True).splitlines()
        for receipt in receipts:
            if 'CLTools_SDK_macOS' not in receipt: continue
            listing=subprocess.run(['pkgutil','--files',receipt],stdout=subprocess.PIPE,text=True).stdout
            for rel in listing.splitlines():
                if not rel.endswith('.sdk'): continue
                candidate=Path(sdk.anchor)/rel
                stub=candidate/'usr/lib/libSystem.tbd'
                if stub.is_file() and 'arm64e.x1' not in stub.read_text():
                    env['SDKROOT']=str(candidate)
                    break
            if env.get('SDKROOT'): break
mode=sys.argv[1:] or ['full']
assert __debug__ and mode in [['full'],['harvest'],['bench'],['core'],['replay'],['k-only'],['shapes'],['statements'],['tagged'],['assertions'],['static'],['mutate']]
def run(name,*args,cwd=work):
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(name+'.log')).write_text(result.stdout)
    if result.returncode:
        for line in result.stdout.splitlines():
            if line.startswith('{"reason":"compiler-message"'):
                message=json.loads(line)['message']
                if message['level']=='error': print(message['rendered'])
        sys.exit(name+' failed\n'+result.stdout[-3000:])
    return result.stdout

def rust():
    tree=Path(env['RUST_TREE']).resolve()
    tests=(tree/'contract/lower/tests/llp1245_regressions.rs').read_text()
    calls=re.findall(r'&source\(("(?:\\.|[^"\\])*")',tests.split('fn a_keyed_reveal_requires')[1].split('#[test]')[0])
    assert len(calls)==4
    (work/'reveal.txt').write_text(''.join(json.loads(s)+'\n' for s in calls))
    command='cargo build --offline --locked --release -p contract-lower --message-format=json'
    log=run('cargo',*command.split(),cwd=tree)
    libs={obj['target']['name']:Path(f) for line in log.splitlines() if line.startswith('{')
          for obj in [json.loads(line)] for f in obj.get('filenames',[]) if f.endswith('.rlib')}
    flags=['rustc','--edition=2021','-O','-Cpanic=abort']
    for d in sorted({Path(f).parent for line in log.splitlines() if line.startswith('{') for f in json.loads(line).get('filenames',[])}):
        flags+=['-L','dependency='+str(d)]
    for k in ['contract_lower','contract_syntax','contract_types','contract_analyze','exact_plan']:
        flags+=['--extern',k+'='+str(libs[k])]
    shutil.copy(tree/'contract/lower/src/shape_types.rs',work/'shape_types.rs')
    (work/'projection.rs').write_text((oracle/'adapter/shape_types.rs').read_text().split('impl Lowerer')[0])
    from controls import reference
    (work/'controls.rs').write_text(reference(tree/'contract/lower/src'))
    shutil.copy(oracle/'harvest.rs',work/'harvest.rs')
    # The live comparison uses only public APIs and the unmodified crate's
    # named-write fixture. Neither executable gets an example FFI binding.
    origin=(tree/'contract/lower/tests/origin_lowering.rs').read_text()
    fixture=origin.split('fn named_add_binds_its_made_key_only_when_read_later_in_the_action()')[1].split('r#"')[1].split('"#;')[0]
    (work/'origin.txt').write_text(fixture)
    shutil.copy(oracle/'live.rs',work/'live.rs')
    run('live_build',*flags,'live.rs')
    run('live','./live')
    run('compile',*flags,'harvest.rs')
    return run('harvest','./harvest'),command,flags

def literal(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join('\\x%02x'%byte for byte in s)+'"'
def words(ns):
    return literal(b''.join(struct.pack('<I',n) for n in ns))
def command(name,keys,expected):
    text=b''
    rows=[]
    for i,key in enumerate(keys.split(',') if keys else []):
        k=key.encode()
        rows.extend([2*i,2*i+1,0xffffffff if key=='-' else len(text),len(k)])
        text+=k
    answer=[0xffffffff if item=='-' else int(item) for item in expected.split(',') if item]
    return f'cl_expressions_check_cmd(name: {literal(name)}, text: {literal(text)}, rows: {words(rows)}, expected: {words(answer)})'

def nums(s):
    return words([int(x) for x in s.split(',') if x])
def shape(text,rows,mods,platforms,enums,answer):
    return f'cl_expressions_shape_check(text: {literal(text)}, shapes: {nums(rows)}, modules: {nums(mods)}, platforms: {nums(platforms)}, enums: {enums}, expected: {nums(answer)})'

def callback(tag,base,argc,direction,opcode,at,inner,split,answer):
    return f'cl_expressions_callback_layout_check(tag: {tag}, base: {base}, argc: {argc}, direction: {direction}, opcode: {opcode}, at: {at}, inner: {inner}, split: {split}, expected: {literal(bytes.fromhex(answer[2:]))})'
def tree(rows,edges,answer):
    return f'cl_expressions_tree_check(rows: {nums(rows)}, edges: {nums(edges)}, expected: {literal(bytes.fromhex(answer))})'
def constant(data,rows,expected,strings):
    return f'cl_expressions_constant_check(data: {literal(bytes.fromhex(data))}, rows: {nums(rows)}, expected: {literal(bytes.fromhex(expected))}, bytes: {literal(bytes.fromhex(strings))})'
def status(name,kind,ret,op):
    return f'(cl_expr_status(name: {literal(name)}, argc: 1, target: {kind})=={(int(ret)<<32)|int(op)})'
def picture(name,want,expected):
    return f'cl_expressions_picture_check(name: {literal(name)}, want: {literal(want)}, expected: {expected})'
def data_message(kind,name,reason,answer):
    return f'cl_expressions_message_equal(kind: {kind}, name: {literal(name)}, reason: {literal(reason)}, expected: {literal(answer)})'
def template(rows,text,expected):
    return f'cl_expressions_template_check(rows: {nums(rows)}, text: {literal(bytes.fromhex(text))}, expected: {literal(bytes.fromhex(expected))})'
def fragment(kind,a,b,n,base,expected):
    return f'cl_expressions_fragment_check(kind: {kind}, a: {a}, b: {b}, n: {n}, pc: {base}, expected: {literal(bytes.fromhex(expected))})'
def enum_case(which,tag,ty,expected):
    # Source is One(7), Empty, or the two-arm field-binding match.
    rows=[1,0,0,int(tag),0]
    rows += [26,0,0,0,0] if which=='1' else [0,0,0,0,0x401c0000]
    rows += [17,0,2,int(ty),0]
    edges=[0,1]
    if which=='2':
        rows += [7,0,0,0,10,8,2,1,0,0,13,3,2,5,0,8,5,1,1,0,7,0,0,1,10,
                 22,6,2,0,0,0,0,0,0,0,18,8,4,1,0]
        edges += [3,4,0,3,6,7,2,5,8,9]
    return f'cl_expressions_tree_check(rows: {words(rows)}, edges: {words(edges)}, expected: {literal(bytes.fromhex(expected))})'
def evaluation(flags,count,items):
    return f'cl_expressions_eval_check(flags: {nums(flags)}, count: {count}, expected: {nums(items)})'
def route(text,fields,items):
    return f'cl_expressions_route_check(text: {literal(text)}, fields: {nums(fields)}, expected: {nums(items)})'
def limit(kind,count,field,code,message):
    return f'cl_expressions_limit_check(kind: {kind}, count: {count}, field: {literal(field)}, id: {literal(code)}, expected: {literal(message)})'
def guards(args,field,steps,converted,word,width):
    return f'cl_expressions_guard_check(args: {args}, field: {field}, steps: {steps}, converted: {converted}, word: {word}, width: {width})'
def malformed(data,error):
    return f'cl_expressions_diagnostic_check(data: {literal(bytes.fromhex(data))}, expected: {literal(error)})'
def replay(data):
    tests=(oracle/'replay.lsrk').read_text()
    for repro in sorted((root/'repro').glob('*.lsrk')):
        tests+='\n'+repro.read_text()
    counts={}
    for line in sorted(data.splitlines(),key=lambda row:row.partition('\t')[0]):
        tag,*fields=line.split('\t')
        call=globals()[tag](*fields)
        n=counts.get(tag,0)
        if n%8==0:
            if counts: tests+='  return true\n'
            tests+=f'\npub fn test_cl_expressions_{tag}_{n}() -> bool:\n  facets fuel\n'
        tests+=f'  if not {call}: return false\n'
        counts[tag]=n+1
    return tests+'  return true\n',counts

snapshot=max((root.parents[2]/'base/snapshot').glob('[0-9][0-9][0-9]'))
extra=(root/'base.txt').read_text().splitlines()
# The combined lower library already includes the lead's num records.
# Check the shared prefix, then use the full upstream copy in this group.
extra.remove('../num/records')
records=root/'vendor/num/records.lsrk'
assert records.read_bytes()==(root.parents[2]/'num/records.lsrk').read_bytes()
assert records.read_bytes().startswith((root.parent/'vendor/num/records.lsrk').read_bytes())
modules=['fields','text','checksum','radix','cursor']+extra
for module in modules:
    filename=module+'.lsrk'
    assert (root.parent/'vendor/base'/filename).read_bytes()==(snapshot/filename).read_bytes(),filename
print('base snapshot',snapshot.name,','.join(modules),flush=True)
parts=(root/'sources.txt').read_text().splitlines()
parts.insert(parts.index('vendor/num/decimal.lsrk'),'vendor/num/records.lsrk')
prefix=library(extra=extra)+'\n'
body='\n'.join(joined(root/p).expandtabs(2) for p in parts)
names=re.findall(r'^(?:pub )?(?:fn|record|const) (\w+)',prefix+body,re.M)
assert len(names)==len(set(names)),[name for name in set(names) if names.count(name)>1]
source=import_records(prefix+body)
shutil.copy(root.parent/'types.lsrk',work/'types.lsrk')
from services import stage,test_visits,mutations as visit_mutations
graph=stage(root,work,source)
stored=oracle/'vectors.tsv'
if mode in [['full'],['harvest'],['core'],['bench']]:
    data,command_line,flags=rust()
    if mode==['harvest']:
        print('Rust capture:',work/'harvest.log')
        sys.exit(0)
    assert data==stored.read_text(), 'Rust vector drift. Inspect harvest.log'
tests,counts=replay(stored.read_text())
(work/'parity.lsrk').write_text(prefix+body+'\n'+tests)
from mutate import shapes,static,assertions,tagged,statements
if mode==['statements']:
    print(statements(root,work,tests,parts,library(extra=['table'])+'\n'))
    sys.exit(0)
if mode==['tagged']:
    print(tagged(root,work,tests,parts,library(extra=['table'])+'\n'))
    sys.exit(0)
if mode==['assertions']:
    print(assertions(root,work,tests))
    sys.exit(0)
if mode==['static']:
    print(static(root,work,tests,parts,library(extra=['table'])+'\n'))
    sys.exit(0)
if mode==['shapes']:
    print(shapes(root,work,tests))
    sys.exit(0)
if mode==['mutate']:
    results=visit_mutations(root,work,graph)
    (work/'results.json').write_text(json.dumps(results))
    sys.exit(0)
log=run('parity',laser,'test','parity.lsrk')
print(log[-240:],flush=True)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
assert total==passed>0
visit_count,visit_commands=test_visits(root,work,laser,run,mode!=['replay'])
if mode==['replay']: sys.exit(0)
native='build visits.lsrk --release --lean --static-lib libexpressions.a --emit-abi abi'
native_log=run('native',laser,*native.split())
if env.get('K_PIN'):
    assert env['K_PIN'][:12] in (work/'abi/visits.rs').read_text().splitlines()[0]
from adapter.run import integrate,bench
if mode==['bench']:
    bench(work,run,flags)
    sys.exit(0)
if mode!=['k-only']:
    run('generated_lib','rustc','--edition=2021','--crate-name=cl_ffi','--crate-type=rlib','-O',
        '-L','.','-lstatic=expressions','abi/expressions.rs','-o','libgenerated.rlib')
    run('generated_build',*flags,oracle/'generated.rs','-L','.','--extern','cl_ffi=libgenerated.rlib')
    generated=run('generated','./generated')
    print(generated,flush=True)
    accepted,refused=map(int,re.search(r'(\d+) accepted, (\d+) refused',generated).groups())
    assert accepted+refused==1_000_000
verify=run('verify',laser,'verify','visits.lsrk','--lean')
assert 'LEAN CHECKED' in verify
approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',native_log).groups())
suite=(prefix+body+'\n'+tests).replace('pub fn test_cl_expressions_', '@export_abi\npub fn test_cl_expressions_')
(work/'suite.lsrk').write_text(suite)
wasm=['build','suite.lsrk','--release','--lean','--target=wasm32']
for name in re.findall(r'pub fn (test_cl_expressions_\w+)\(',suite):
    wasm+=['--wasm-export','laser_'+name]
run('wasm',laser,*wasm)
print(run('wasm_test','node',oracle/'wasm.js',str(total)),flush=True)
if mode==['k-only']:
    print('K only',approved,'Lean certified,',sites-approved,'residual checks')
    sys.exit(0)
faults=[('modules[j]!=0 or','modules[j]==0 or'),('size+i\n','size+i+1\n'),('b"title text url files "', 'b"url text title files "')]
faults.extend([
    ('      if found!=CL_NONE: return CL_NONE\n      found=i', '      found=i'),
    ('if (mode>>32)==2 and as_u32(mode)!=CL_NONE:', 'if (mode>>32)==2:'),
    ('if budget.steps>=32768:', 'if budget.steps>32768:'),
    ('if tag==31: op=49', 'if tag==31: op=48'),
    ('if tag==33: return plan_asm_store_slot', 'if tag==33: return plan_asm_load_slot'),
    ('        op=14', '        op=13'),
    ('if phase==2:\n        if cursor[2]', 'if phase==1:\n        if cursor[2]'),
    ('and want==2 and same_entity', 'and want==2 and not same_entity'),
    ('if body>=rows.len/5 or rows[body*5]<32:', 'if body>=rows.len/5 or rows[body*5]<=32:'),
])
assert all(body.count(old)==1 for old,_ in faults)
if mode==['full']:
    # Two mutation replays beside the two Cargo jobs. All edits are in
    # kmutate's own copy. Neither workload writes the other's inputs.
    released=work/'cargo-finished'
    released.unlink(missing_ok=True)
    mutations=subprocess.Popen([sys.executable,'-B',str(oracle/'check.py'),'mutate'],
                               env=dict(env,CL_EXPRESSIONS_RELEASED=str(released)))

try:
    for i,(old,new) in enumerate(faults):
        (work/'fault.lsrk').write_text(prefix+body.replace(old,new)+'\n'+tests)
        p=subprocess.run([laser,'test','fault.lsrk'],cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/f'fault{i}.log').write_text(p.stdout)
        assert p.returncode and 'FAIL test_cl_expressions_' in p.stdout,p.stdout[-300:]
        print('rejected',i+1,old.strip(),flush=True)
    if mode==['full']:
        integrated=integrate(work,run)
finally:
    if mode==['full']:
        released.touch()
        result=mutations.wait()
ev=dict(base_snapshot=snapshot.name,base_checked=modules,unique_declarations=len(names),host=platform.platform(),pins=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN']),
        rust=run('rust','rustc','--version').strip(),
        compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
        source_sha256=graph['expressions.lsrk'],modules_sha256=graph,
        vectors_sha256=hashlib.sha256(stored.read_bytes()).hexdigest(),
        rung1=dict(commands=['laser '+native,'laser verify visits.lsrk --lean'],approved=approved,residual=sites-approved),
        rung2=dict(commands=[command_line,'rustc -O harvest.rs && ./harvest','laser test parity.lsrk',*visit_commands,'laser test fault.lsrk','laser '+' '.join(wasm),'node oracle/wasm.js '+str(total)],vectors=counts,tests=passed+visit_count,wasm_tests=total+visit_count,visits_tests=visit_count,mutations_refused=len(faults)))
ev['rung2']['generated_static_values']=dict(command='rustc -O oracle/generated.rs && ./generated',seed=1243,accepted=accepted,refused=refused)
print(ev['rung1'],counts,flush=True)
if mode==['full']:
    ev['rung3']=integrated
    assert result==0,'unaccounted mutations'
    ev['rung2']['kmutate']=json.loads((work/'samples/results.json').read_text())
    ev['rung2']['commands'].append('./check.sh mutate')
    prior=json.loads((oracle/'prior-mutations.json').read_text())
    ev['rung2']['retained_mutations']=dict(commit=prior['commit'],compiler=prior['compiler'],samples=list(prior['results']))
report=json.dumps(ev,indent=2)+'\n'
(work/'evidence.json').write_text(report)
print('Evidence:',work/'evidence.json')
