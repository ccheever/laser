import tempfile,json,os,sys,re,subprocess,platform,shlex,hashlib
from pathlib import Path
from sources import sections,join as assemble
env=os.environ
root=Path.cwd()
oracle=root/'oracle'
work=Path(env['TMPDIR']).resolve()
rust=Path(env.get('RUST_TREE','.')).resolve()
crate=rust/'toolchain/web-bake'
laser=env['LASER']
mode=sys.argv[1:] or ['check']
# The check writes no tracked file while it runs. `record` copies the
# finished evidence (and bench.csv) into the crate after every stage passed.
record='record' in mode
mode=[m for m in mode if m!='record'] or ['check']
evidence=dict(host=platform.system()+' '+platform.machine(),compiler=env['K_PIN'],
              rust_pin=env['EXACT3_PIN'],commands=[],lean={},tests={},mutations=[])
os.chdir(work)

def run(rung,*args,cwd=work,negative=False,extra=None,quiet=False):
    args=list(map(str,args))
    name=shlex.join(args)
    for path,var in [(laser,'LASER'),(work,'WORK'),(root,'SRC'),(rust,'RUST_TREE')]:
        name=name.replace(str(path),'$'+var)
    print(name,flush=True)
    p=subprocess.run(args,cwd=cwd,env={**env,**(extra or {})},stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,text=True)
    if (p.returncode!=0)!=negative or (negative and 'FAIL test_' not in p.stdout):
        print(p.stdout[-4000:])
        raise SystemExit('unexpected result '+name)
    if not quiet: print(p.stdout[-400:])
    evidence['commands'].append(dict(rung=rung,command=name,exit=p.returncode))
    return p.stdout

def join(files):
    return assemble(files,root)

def build(unit,body):
    path=unit+'.lsrk'
    Path(path).write_text(body)
    for target,flags in [('native',['--emit-abi','abi','--static-lib','lib'+unit+'.a']),
                         ('wasm32',['--target=wasm32','-o',unit+'.wasm'])]:
        log=run(1,laser,'build',path,'--lean','--release',*flags,quiet=True)
        pattern = (r'(\d+)/(\d+) CheckIr sites approved by Lean' if target=='native'
                   else r'LEAN (\d+)/(\d+)')
        a,b=map(int,re.search(pattern,log).groups())
        assert 0<=a<=b
        evidence['lean'][unit+'_'+target]=dict(approved=a,residual=b-a)

def replay(unit,source,faults,pilot=()):
    path=unit+'_test.lsrk'
    Path(path).write_text(source)
    # Native runs on a loaded machine can pass the default five minutes.
    pilot=(*pilot,'--native-timeout-ms','3600000')
    data=json.loads(run(2,laser,'test',path,'--json',*pilot))
    assert data['ok'] and data['passed'] and len(data['arms'])==3
    # An entry error leaves failed at 0: require the one file, complete,
    # with every test passed.
    assert data['entry_errors']==0 and [e['path'] for e in data['entries']]==[path]
    entry=data['entries'][0]
    assert entry['status']=='complete' and all(t['status']=='passed' for t in entry['tests'])
    assert len(entry['tests'])==data['passed']==len(re.findall(r'^(?:pub )?fn test_\w*\(\)',source,re.M))
    evidence['tests'][unit]=data['passed']
    for old,new in faults:
        assert old in source,old
        Path('mutant.lsrk').write_text(source.replace(old,new,1))
        run(2,laser,'test','mutant.lsrk',*pilot,negative=True,quiet=True)
        evidence['mutations'].append([unit,old,new])

def libraries():
    log=run(2,'cargo','test','--offline','--locked','--no-run','--message-format=json-render-diagnostics',
            '-p','exact-web-bake',cwd=rust,quiet=True)
    libs={}
    quotes=[]
    paths=set()
    for line in log.splitlines():
        if not line.startswith('{'): continue
        row=json.loads(line)
        if row.get('reason')!='compiler-artifact': continue
        for f in row['filenames']:
            if f.endswith(('.rlib','.so','.dylib')):
                paths.add(str(Path(f).parent))
                # Cargo also builds syn 3 and proc-macro copies of these
                # libraries. Select the application dependencies explicitly.
                name=row['target']['name']
                if name=='syn' and ('@2.' not in row['package_id'] or 'extra-traits' not in row['features']): continue
                if name=='quote' and f.endswith('.rlib'): quotes.append(f)
                libs[name]=f
    if len(quotes)>1:
        # Both host and target quote have the same version and features.
        # Match Cargo's dependency fingerprint of the selected syn library.
        def fingerprint(path,stem):
            return Path(path).parents[1]/'fingerprint'/stem
        syn=json.loads(fingerprint(libs['syn'],'lib-syn.json').read_text())
        want=next(dep[3] for dep in syn['deps'] if dep[1]=='quote')
        libs['quote']=next(q for q in quotes if int.from_bytes(bytes.fromhex(
            fingerprint(q,'lib-quote').read_text().strip()),'little')==want)
    return libs,['-Ldependency='+p for p in sorted(paths)]

def compile_rs(name,source,deps,flags=(),rung=2,extra=None):
    args=['rustc','--edition=2021','-Cstrip=symbols',source,*paths]
    for dep in deps.split():
        args+=['--extern',dep+'='+libs[dep]]
    # Build directories vary across machines. Keep resolved paths out of the receipt.
    Path('link.args').write_text('\n'.join(map(str,args[1:]))+'\n')
    run(rung,'rustc','@link.args',*flags,'-o',name,extra=extra)
    evidence['commands'][-1].update(source=Path(source).name,dependencies=deps)

def vectors(name,*args):
    if name=='diagnostics': data=run(2,'./json_inputs',quiet=True)
    elif name=='publication': data=run(2,'./cli_oracle',quiet=True)
    else: data=run(2,'./vectors',crate/'tests/refusals.rs',*args,quiet=True)
    path=oracle/(name+'.lsrk')
    if 'harvest' in mode: path.write_text(data)
    assert data==path.read_text(),name
    evidence.setdefault('vectors',{})[name]=dict(count=data.count('pub fn test_'),sha256=hashlib.sha256(data.encode()).hexdigest())
    return data

run(1,'python3',root/'../../base/refresh.py',root/'vendor/base/006')
def names_table():
    # names.lsrk mirrors wasmparser's operator visit names and proposal
    # groups: regenerate it from the source of the wasmparser that wasmi
    # uses and compare bytes. kmutate's engine group compares with this copy.
    out=run(2,'cargo','metadata','--format-version','1','--offline','--locked',cwd=rust,quiet=True)
    meta=json.loads(next(line for line in out.splitlines() if line.startswith('{')))
    pkgs={p['id']:p for p in meta['packages']}
    wasmi=next(n for n in meta['resolve']['nodes'] if pkgs[n['id']]['name']=='wasmi')
    parser=next(pkgs[d['pkg']] for d in wasmi['deps'] if pkgs[d['pkg']]['name']=='wasmparser')
    src=Path(parser['manifest_path']).parent/'src'
    table=run(2,'python3',oracle/'visit_names.py',src/'binary_reader.rs',src/'lib.rs',quiet=True)
    assert table==(root/'names.lsrk').read_text(),'names.lsrk differs from wasmparser '+parser['version']
    Path('names.expected').write_text(table)
    evidence['names_table']=dict(wasmparser=parser['version'],sha256=hashlib.sha256(table.encode()).hexdigest())

def vm_section():
    # Vectors that run out of 10M fuel need more Pilot steps than the default.
    vm=join(sections['interp']+['oracle/evaluate','oracle/limits'])+vectors('modules','vm')
    # NaN selection vectors expose NaN bits, a property of the host's
    # floating point (WORKAROUNDS R4). K computes them as wasmi does on
    # x86-64; elsewhere this step is skipped by name.
    if platform.machine() in ('x86_64','AMD64'): vm+=vectors('nan','nan')
    else: evidence.setdefault('not_run',[]).append('vm NaN selection vectors: NaN bits are a host property (R4)')
    replay('vm',vm,VM_FAULTS,('--pilot-fuel','4000000000'))
VM_FAULTS=[('if index[WB_H_EXPORTS+WB_X_MEMORY]!=(3<<28)','if false'),('required_fuel=")','required_fuel: ")'),
           ('trap=WT_DIV_ZERO','trap=WT_OVERFLOW'),('if eng[f]==0:','if false:'),('if frames.len>=WB_DEPTH','if frames.len>WB_DEPTH'),
           ('return wb_trap_text(code: kind','return wb_trap_text(code: WT_FUEL')]
if mode[:1]==['vm']:
    # The engine section alone: stock-crate vectors and the 3-arm replay.
    libs,paths=libraries()
    compile_rs('vectors',oracle/'vectors.rs','exact_web_bake exact_plan wat serde_json exact_static_web')
    names_table()
    vm_section()
    print(json.dumps(evidence['tests']),json.dumps(evidence['mutations']))
    sys.exit()
# The port caps each source file at 1,500 lines; the integration refuses more.
long=[(str(f.relative_to(root)),n) for f in sorted(root.rglob('*')) if f.is_file()
      and f.suffix in ('.lsrk','.rs','.py','.js','.sh','.md') and (n:=f.read_text().count('\n'))>1500]
assert not long,long
core=join(dict.fromkeys(sections['interp']+sections['cli']))
# Check the exact release join, including unchanged vendor code. The
# pinned compiler also rejects unknown calls and oversized Wasm frames.
names=re.findall(r'^(?:pub )?(?:fn|record|owner|sum|const) (\w+)',core,re.M)
assert len(names)==len(set(names))
assert not re.search(r'Slice\[i64\]|\d+\.\d+f32\b',core)
sizes=[int(bits)*int(n)//8 for bits,n in re.findall(r'FixedArray\[[ui](\d+),\s*(\d+)\]',core)]
dynamic=[line.strip() for line in core.splitlines() if 'eq_at(' in line and 'b"' not in line]
assert all('.len' in line for line in dynamic)
evidence['audit']=dict(declarations=len(names),largest_fixed_array_bytes=max(sizes),dynamic_comparisons=dynamic)
build('wb',core)
build('guest',join(sections['guest']))
run(1,'clang','--target=wasm32-unknown-unknown','-ffreestanding','-ffp-contract=off','-DLASER_FREESTANDING','-Oz','-ffunction-sections','-c','abi/guest.c','-o','guest.o')
if mode==['build']: sys.exit()
evidence['rustc']=run(2,'rustc','--version').strip()
libs,paths=libraries()
if mode in (['check'],['harvest']):
    stock=run(2,'cargo','test','--offline','--locked','-p','exact-web-bake','--','--test-threads=1',cwd=rust)
    evidence['tests']['stock']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',stock)))
env['WB_DIR']=str(work)
env['CARGO_MANIFEST_DIR']=str(crate)
env['CARGO_BIN_EXE_exact-web-bake']=str(work/'bake')
env['CARGO_TARGET_TMPDIR']=str(work)
def constants():
    Path('constants.rs').write_text(run(3,'node',oracle/'limits.js'))
def adapter():
    constants()
    compile_rs('libexact_web_bake.rlib',oracle/'adapter/lib.rs','serde',['--crate-name','exact_web_bake','--crate-type','rlib','-L.','-lstatic=wb'],3)
    libs['exact_web_bake']=str(work/'libexact_web_bake.rlib')
    for name,deps in [('refusals','exact_web_bake exact_plan wat wasmparser contract serde_json tempfile'),('cargo_reuse','exact_plan contract serde_json tempfile')]:
        compile_rs(name,crate/('tests/'+name+'.rs'),deps,['--test'],3)
    for f in ['main.rs','selection.rs','guest.rs']:
        source=(oracle/'adapter'/f).read_text()
        if f!='guest.rs':
            original=(crate/'src'/f).read_text()
            blocks=re.findall(r'(?ms)^#\[test\]\nfn .*?^}\n',original)
            assert len(blocks)==original.count('#[test]')
            source+='\n'+'\n'.join(blocks)
        Path(f).write_text(source)
    deps='exact_web_bake exact_static_web exact_plan contract tempfile'
    compile_rs('bake','main.rs',deps,[],3)
    compile_rs('unit','main.rs',deps,['--test'],3)
    if mode in (['check'],['harvest']): cli_probe(deps)

def probe():
    # A separate, instrumented facade can skip exactly one binding call.
    # The production test binaries never link this library.
    constants()
    bindings=Path('abi/wb.rs').read_text()
    hooks=dict(words='0',storage='0',capacity='0',engine='0',work='false',built='true',count='true',counts='true',new='true',at='true',
               fields='0',refusal='0',compile='1',batch='2',request='10',evaluate='8',
               replay='0',step='2',finish='5',id='0',error='0')
    cli_hooks=dict(command='6',usage='0',json_error='0',prepare='8',package='0',sources='0',
                   build='11',publish='8',line='false',export_type='4',project='7',metadata='5',relative='0',
                   changed='false',manifest='0',sha='false',crate='false',dispatch='0',
                   trace_module='0',trace_work='0',trace_tuple='0')
    for function,value in {**hooks,**cli_hooks}.items():
        bindings,n=re.subn(r'(pub fn wb_'+function+r'\(.*?\) -> .*?\{)',lambda m:m[0]+
            '\n if std::env::var("SKIP").as_deref()==Ok("'+function+'"){return Ok('+value+');}',bindings)
        assert n==1,function
    Path('skip.rs').write_text(bindings)
    Path('instrumented.rs').write_text((oracle/'adapter/lib.rs').read_text().replace('/abi/wb.rs','/skip.rs'))
    compile_rs('libinstrumented.rlib','instrumented.rs','serde',['--crate-name','exact_web_bake','--crate-type','rlib','-L.','-lstatic=wb'],3)
    original=libs['exact_web_bake']
    libs['exact_web_bake']=str(work/'libinstrumented.rlib')
    compile_rs('skip',oracle/'probe.rs','exact_web_bake exact_plan serde_json wat',[],3)
    libs['exact_web_bake']=original
    reference=run(2,'./reference')
    assert reference==run(3,'./skip',extra={'SKIP':''})
    for function in hooks:
        p=subprocess.run(['./skip'],env={**env,'SKIP':function},capture_output=True,text=True)
        if p.returncode==0 and p.stdout==reference:
            raise SystemExit('adapter bypass survived '+function)
        evidence['commands'].append(dict(rung=3,command='SKIP='+function+' ./skip',exit=p.returncode))
    evidence['bypasses_refused']=list(hooks)

def cli_probe(deps):
    original=libs['exact_web_bake']
    libs['exact_web_bake']=str(work/'libinstrumented.rlib')
    compile_rs('probe_bake','main.rs',deps,[],3)
    compile_rs('probe_unit','main.rs',deps,['--test'],3)
    libs['exact_web_bake']=original
    evidence['cli_bypasses_refused']=[]
    run(3,'./probe_unit','build_prepares',extra={'SKIP':''})
    run(3,'./probe_unit','generated_manifest_argument',extra={'SKIP':''})
    for function in ['prepare','sources','package','relative']:
        case='generated_manifest_argument' if function=='relative' else 'build_prepares'
        p=subprocess.run(['./probe_unit',case],env={**env,'SKIP':function},capture_output=True)
        assert p.returncode and b'test result: FAILED' in p.stdout,function
        evidence['cli_bypasses_refused'].append(function)
        evidence['commands'].append(dict(rung=3,command='SKIP='+function+' ./probe_unit '+case,exit=p.returncode))
    with tempfile.TemporaryDirectory(dir=work) as directory:
        Path(directory,'app.json').write_text('{"rust":')
        for function,args in [('command',['plan']),('usage',['plan']),('refusal',['plan']),('json_error',['build',directory])]:
            def observe(binary,skip):
                p=subprocess.run([str(binary),*args],env={**env,'SKIP':skip},capture_output=True)
                evidence['commands'].append(dict(rung=3,command='SKIP='+skip+' '+Path(binary).name+' '+args[0],exit=p.returncode))
                return (p.returncode,p.stdout)
            want=observe(Path(env['CARGO_TARGET_DIR'])/'debug/exact-web-bake','')
            assert want[0] and observe('./probe_bake','')==want,function
            assert observe('./probe_bake',function)!=want,function
            evidence['cli_bypasses_refused'].append(function)
    env['WB_PROBE']=str(work/'probe_bake')

def guest_probe():
    # Build an isolated cdylib from the selected fixture and K object.
    # Interpose only on the six actual externs. A skipped call leaves
    # its result slot untouched and returns the normal ABI status.
    guest=Path(Path('guest-path').read_text())
    cache=work/'adapter-cache/exact-web-bake'/guest.stem
    src=next(p.parent for p in cache.glob('*/module.rs') if
             p.read_bytes()==Path('guest.rs').read_bytes() and
             (p.parent/'guest.o').read_bytes()==Path('guest.o').read_bytes())
    import shutil
    with tempfile.TemporaryDirectory(dir=work) as d:
        folder=Path(d)
        for file in ['Cargo.toml','Cargo.lock','selected.rs']:
            shutil.copy(src/file,folder/file)
        s=Path('guest.rs').read_text()
        s+='\nstatic mut SKIP: u32=0;\n#[unsafe(no_mangle)] pub extern "C" fn test_skip(i:u32){unsafe{SKIP=i;}}\n'
        externs=re.findall(r'fn (laser_wb_\w+)\((.*?)\) -> u32;',s)
        assert len(externs)==6
        for i,(name,args) in enumerate(externs,1):
            call=', '.join(x.split(':')[0].strip() for x in args.split(','))
            s=s.replace('fn '+name+'(', '#[link_name="'+name+'"] fn ffi_'+name+'(')
            s+=f'unsafe fn {name}({args})->u32{{unsafe{{if SKIP=={i}{{0}}else{{ffi_{name}({call})}}}}}}\n'
        (folder/'module.rs').write_text(s)
        output=work/'probe-cache'
        run(3,'cargo','build','--offline','--locked','--release','--target','wasm32-unknown-unknown',
            '--manifest-path',folder/'Cargo.toml',extra=dict(CARGO_TARGET_DIR=str(output),
            CARGO_ENCODED_RUSTFLAGS='-C\x1flink-arg=--max-memory=67108864\x1f-C\x1flink-arg='+str(work/'guest.o')))
        observed=json.loads(run(3,'node',oracle/'guest_probe.js',
            next((work/'reference-cache/wasm32-unknown-unknown/release').glob('*.wasm')),
            output/'wasm32-unknown-unknown/release'/guest.name))
        evidence['guest_bypasses_refused']=observed['names']
        evidence['tests']['guest_traps']=observed['traps']

def integrated():
    for name in ['unit','refusals','cargo_reuse']:
        log=run(3,'./'+name,'--nocapture')
        evidence['tests'][name]=int(re.search(r'test result: ok. (\d+) passed',log).group(1))
    if 'stock' in evidence['tests']:
        assert evidence['tests']['stock']==sum(evidence['tests'][group] for group in ('unit','refusals','cargo_reuse'))
    product=tempfile.mkdtemp(dir=work)
    log=run(3,'cargo','test','--offline','--locked','-p','exact-static-web','--lib','--','--ignored','--test-threads=1','rust_app_data','--nocapture',cwd=rust,extra={'EXACT_WEB_BAKE':str(work/'bake'),'EXACT_APP_DATA_PRODUCT':product})
    evidence['tests']['publisher']=int(re.search(r'test result: ok. (\d+) passed',log).group(1))
    expected=re.findall(r'^fn .*rust_app_data.*\(', (rust/'web/src/app_data_publication_tests.rs').read_text(),re.M)
    assert expected and evidence['tests']['publisher']==len(expected)
if mode==['guest']:
    adapter()
    compile_rs('cli_oracle',oracle/'cli.rs','sha2 tempfile contract')
    vectors('publication')
    guest_probe()
    sys.exit()
if mode==['integrate']:
    adapter()
    integrated()
    sys.exit()
if mode==['adapter']:
    adapter()
    run(3,'./refusals','seeded_module','seeded_preview','--nocapture')
    sys.exit()

if mode==['bench']:
    Path('bench.rs').write_bytes((oracle/'bench.rs').read_bytes())
    compile_rs('bench','bench.rs','exact_web_bake serde_json',['-O','-L.','-lstatic=wb'])
    log=run(2,'./bench')
    Path('bench.csv').write_text('pair,rust_ns,k_ns,length,rust_buffer,k_buffer\n'+log)
    if record: (root/'bench.csv').write_bytes(Path('bench.csv').read_bytes())
    print(log)
    sys.exit()
names_table()
compile_rs('debug_table',root/'../../plan/oracle/debug_table.rs','',['-O'])
assert run(2,'./debug_table',quiet=True)==(root/'vendor/plan/debug.lsrk').read_text()
compile_rs('generate',oracle/'generate.rs','exact_web_bake exact_plan serde_json',['-O','-L.','-lstatic=wb'])
compile_rs('selection_inputs',oracle/'selection_inputs.rs','exact_web_bake exact_plan quote serde serde_json syn sha2',['-O','-L.','-lstatic=wb'])
evidence['generated']=dict.fromkeys(['value','memory','package','sources','metadata','export','project','refusal','guest','wire'])
totals=json.loads(run(2,'./generate'))+json.loads(run(2,'./selection_inputs'))
for i,key in enumerate(evidence['generated']):
    evidence['generated'][key]=dict(ok=totals[2*i],err=totals[2*i+1])
# R11: one million seeded modules through compile, evaluation and fuel.
compile_rs('wasm_inputs',oracle/'wasm_inputs.rs','exact_web_bake exact_plan serde_json wasmi',['-O','-L.','-lstatic=wb'])
# kmutate's engine group relinks the generator against each mutant.
Path('wasm_inputs.args').write_bytes(Path('link.args').read_bytes())
evidence['generated']['wasm']=json.loads(run(2,'./wasm_inputs','1000000','8602549806002536449'))
compile_rs('reference',oracle/'probe.rs','exact_web_bake exact_plan serde_json wat')
probe()
compile_rs('vectors',oracle/'vectors.rs','exact_web_bake exact_plan wat serde_json exact_static_web')
tests=join(sections['work'])+join(['oracle/work'])+vectors('counts')
evidence["tests"]["wasm"]=int(run(2,"node",oracle/"wasm.js",oracle/"counts.lsrk"))
replay('work',tests,[('bank[op]+=1','bank[op]+=2'),('WB_VALUE: u64=16777216','WB_VALUE: u64=16777215')])
fmt=join(sections['refusal']+['oracle/format'])+vectors('errors','refusal')
replay('refusal',fmt,[('if base_validate(s)!=as_u64(s.len): return 0xffffffff','if false: return 0xffffffff'),('if present:', 'if not present:'),('fields[2]=1','fields[2]=0'),('fields[1]=1','fields[1]=0')])
vm_section()
adapter()
compile_rs('json_inputs',oracle/'json_inputs.rs','serde_json')
compile_rs('cli_oracle',oracle/'cli.rs','sha2 tempfile contract')
cli=join(sections['cli']+['oracle/guest_cases','oracle/cli_cases'])+vectors('publication')+vectors('diagnostics')
plan_hooks=Path('bypasses').read_text().split()
assert plan_hooks
evidence['cli_bypasses_refused']+=plan_hooks
for files,key in [(['main','selection'],'cli_bypasses_refused'),(['lib'],'bypasses_refused')]:
    used=set(re.findall(r'k::wb_(\w+)', ''.join((oracle/'adapter'/(f+'.rs')).read_text() for f in files)))
    assert set(evidence[key])==used,used.symmetric_difference(evidence[key])
guest_probe()
def entry_controls(files,pattern,refused,group):
    # R9 per entry: every function of the adapter that reaches K calls a
    # binding no other entry calls, and skipping that binding failed the
    # probe above. An entry that called K and then returned Rust's answer
    # would leave the probe's output unchanged under that skip, so the
    # check refuses it for each entry, not only for one.
    src=''.join((oracle/'adapter'/(f+'.rs')).read_text() for f in files)
    calls={}
    for part in re.split(r'\n(?=\s*(?:pub )?(?:unsafe )?(?:extern "C" )?fn \w+)',src):
        m=re.match(r'\s*(?:pub )?(?:unsafe )?(?:extern "C" )?fn (\w+)',part)
        if m and not m[1].startswith('laser_wb_'):
            used=set(re.findall(pattern,part))
            if used: calls[m[1]]=used
    count={}
    for used in calls.values():
        for b in used: count[b]=count.get(b,0)+1
    for name,used in calls.items():
        assert any(count[b]==1 and b in refused for b in used),(group,name,used)
    evidence.setdefault('adapter_entries',{})[group]=dict(entries=len(calls),refused=len(calls))
entry_controls(['lib'],r'k::wb_(\w+)',evidence['bypasses_refused'],'library')
entry_controls(['main','selection'],r'k::wb_(\w+)',evidence['cli_bypasses_refused'],'cli')
entry_controls(['guest'],r'laser_wb_(\w+)\(',evidence['guest_bypasses_refused'],'guest')
replay('cli',cli,[('if code==19: return wb_put','if code==29: return wb_put'),('if step==2 and not trace','if step==2 and trace'),('if mode==0: return 1','if mode==0: return 2'),('if len>input.len-15','if len>=input.len-15'),('if fallback!=1','if fallback==1'),('if step==6 and packed','if step==5 and packed'),('dst[1]=as_u8(payload)','dst[1]=0')])
integrated()
def sweep_status():
    # A recorded kmutate result counts while the inputs it was computed on
    # are unchanged (oracle/sweep_hash.py); the check does not rerun it.
    from sweep_hash import record
    status={}
    for tsv in sorted((root/'oracle/sweeps').glob('*.tsv')):
        rows=[line.split('\t') for line in tsv.read_text().splitlines()[1:]]
        row=dict(seeded=len(rows),refused=sum(r[5]=='refused' for r in rows),
                 survived=sum(r[5]=='SURVIVED' for r in rows))
        side=tsv.with_suffix('.json')
        if side.exists():
            rec=json.loads(side.read_text())
            row.update(pin=rec['pin'],current=record(tsv.stem,rec['group'],root)['sha256']==rec['sha256'])
        else:
            row.update(pin=None,current=False)
        status[tsv.stem]=row
    evidence['sweeps']=status
    print('sweeps current:',sorted(k for k,v in status.items() if v['current']),flush=True)
    print('sweeps stale or unhashed:',sorted(k for k,v in status.items() if not v['current']),flush=True)
sweep_status()
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print('evidence:',work/'evidence.json',flush=True)
if record: (root/'evidence.json').write_bytes(Path('evidence.json').read_bytes())
# R3: committed evidence must name the compiler and rustc this run used.
# `record` replaces it; a plain run on a stale copy fails after every stage.
kept=json.loads((root/'evidence.json').read_text()) if (root/'evidence.json').exists() else {}
stale={k:(kept.get(k),evidence[k]) for k in ('compiler','rustc') if k in evidence and kept.get(k)!=evidence[k]}
if stale: sys.exit(f'committed evidence.json names another toolchain {stale}; rerun ./check.sh record')
