import gzip, re, struct, hashlib, json, os, platform, shlex, subprocess, sys
from pathlib import Path
from audit import audit
from concurrent.futures import ThreadPoolExecutor
from sample import sample

env = os.environ
src = Path(__file__).resolve().parents[1]
mode=sys.argv[1:]
assert mode in [[],['build'],['bench'],['ownerbench']], mode
rust_tree = Path(env['RUST_TREE']) if mode!=['build'] else None
work = Path(env['TMPDIR'])/(mode[0] if mode in [['build'],['bench']] else 'values')
work.mkdir(exist_ok=True)
laser = env['LASER']
os.chdir(work)
def revision(root):
    return subprocess.check_output(['git','-C',root,'rev-parse','HEAD'],text=True).strip()

def compiler_commit():
    pin=env.get('K_PIN') or env.get('LASER_PIN')
    if pin:
        assert not env.get('LASER_PIN') or pin==env['LASER_PIN']
        return pin
    return revision(env.get('LASER_REPO',Path(laser).resolve().parent))

pin_source = '$K_PIN' if env.get('K_PIN') else '$LASER_PIN' if env.get('LASER_PIN') else 'git -C <compiler checkout> rev-parse HEAD'
receipt = dict(compiler_pin=compiler_commit(),compiler_pin_command=pin_source,
               compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
               host=platform.platform(),rungs={'1':[], '2':[], '3':[]},ok=False)
if rust_tree:
    receipt['exact3_pin']=env.get('EXACT3_PIN') or revision(rust_tree)
    receipt['rustc']=subprocess.check_output([env['PLAN_RUSTC'],'--version'],text=True).strip()
    receipt['rustc_command']='rustc --version'
    print(receipt['rustc'],flush=True)
print('compiler',receipt['compiler_pin'],flush=True)

def portable(s):
    for path,key in [(work,'WORK'),(rust_tree,'RUST_TREE'),(src,'SRC'),(src.parent,'PLAN'),(laser,'LASER'),
                     (env.get('PLAN_RUSTC'),'PLAN_RUSTC'),(env['CARGO_TARGET_DIR'],'CARGO_TARGET_DIR')]:
        if path: s=s.replace(str(path),'$'+key)
    return s

def run(rung, *args, cwd=work, expect_fail=None):
    args = list(map(str, args))
    if args[0]==laser and '--target=native64' in args and Path(args[2]).read_text().startswith('from '):
        args.remove('--target=native64')
    name = portable(shlex.join(args))
    print(name,flush=True)
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    track = dict(command=name, exit=p.returncode, cwd=portable(str(cwd)))
    receipt['rungs'][str(rung)].append(track)
    if expect_fail and p.returncode and 'FAIL test_plan_'+expect_fail in p.stdout:
        track['rejected']=expect_fail
        return
    if p.returncode or expect_fail:
        track['failure']=p.stdout[-2000:]
        print(p.stdout[-3000:])
        raise RuntimeError(name)
    if '--json' in args:
        data=json.loads(p.stdout)
        assert data['ok']
        if 'passed' in data:
            assert data['passed'] and not data['failed'] and set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            track.update(passed=data['passed'], arms=data['arms'])
        else:
            assert data['verification_mode']=='lean4' and data['lean_certify_ok']
            track.update(approved=data['lean_approved_sites'], sites=data['lean_total_sites'],residual=len(data['lean_residuals']))
        print(track,flush=True)
    return p.stdout

def libraries(log):
    # Only use files emitted by this Cargo invocation, regardless of target layout.
    paths=set()
    for line in log.splitlines():
        if not line.startswith('{"reason":'):
            continue
        msg=json.loads(line)
        if msg['reason']=='compiler-artifact':
            paths.update(f for f in msg['filenames'] if f.endswith('.rlib'))
    assert paths
    return sorted(paths)

def rust(name, *extra):
    paths=sorted({str(Path(p).parent) for p in reference})
    plan,=[p for p in reference if Path(p).name=='libexact_plan.rlib']
    run(2,env['PLAN_RUSTC'],'--edition=2021','-Copt-level=3','-Cpanic=abort','-Clto=fat',src/'oracle'/(name+'.rs'),
        '--extern','exact_plan='+plan,*['-Ldependency='+p for p in paths],*extra,'-o',name)
    return run(2,'./'+name)

def join(*parts):
    return '\n'.join((src/(part+'.lsrk')).read_text() for part in parts)

def build(name,body):
    path=Path(name+'.lsrk')
    path.write_text(body)
    run(1,laser,'verify',path,'--target=native64','--lean','--json')
    run(1,laser,'build',path,'--target=native64','--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')

def replay(name,body,vectors):
    blob=Path(name+'.bin').read_bytes()
    assert gzip.decompress((src/'oracle'/(name+'.bin.gz')).read_bytes())==blob
    receipt.setdefault('vectors',{})[name]=dict(count=vectors,sha256=hashlib.sha256(blob).hexdigest())
    data=''.join(f'\\x{x:02x}' for x in blob)
    test=body+join('oracle/'+name)+f'\npub fn test_plan_{name}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_values_{name}s(b"{data}")\n'
    audit(test)
    path=Path(name+'_test.lsrk')
    path.write_text(test)
    run(2,laser,'test',path,'--target=native64','--json')
    return test

def mutate(name,body,edits):
    for key,old,new in edits:
        assert body.count(old)==1,old
        path=Path('fault_'+key+'.lsrk')
        path.write_text(body.replace(old,new))
        run(2,laser,'test',path,'--target=native64',expect_fail=name)

def batches(name,body,runner):
    data=Path(name+'.bin').read_bytes()
    start=i=count=0
    test=body
    while i<len(data):
        i+=4+struct.unpack_from('<I',data,i)[0]
        count+=1
        if i-start>=24000 or i==len(data):
            block=''.join(f'\\x{x:02x}' for x in data[start:i])
            test+=f'\npub fn test_plan_{name}_{count}() -> bool:\n\tfacets no_gc, fuel\n\treturn {runner}(b"{block}")\n'
            start=i
    assert i==len(data)
    audit(test)
    path=Path(name+'_test.lsrk')
    path.write_text(test)
    assert gzip.decompress((src/'oracle'/(name+'.bin.gz')).read_bytes())==data
    receipt['vectors'][name]=dict(count=count,sha256=hashlib.sha256(data).hexdigest())
    print(name,count,flush=True)
    run(2,laser,'test',path,'--json')
    return test

def integrate(name):
    import re
    from adapter.prepare import prepare
    dest=work/'integrated'
    prepare(rust_tree,dest)
    run(3,env['PLAN_RUSTC'],'--edition=2024','-O','--crate-name','plan_values_k','--crate-type','rlib',
        name+'abi/'+name+'.rs','-Lnative='+str(work),'-lstatic='+name,'--out-dir',work)
    env['RUSTFLAGS']=env['RUSTDOCFLAGS']='-Ldependency='+str(work)+' --extern plan_values_k='+str(work/'libplan_values_k.rlib')
    receipt['flags']=portable(env['RUSTFLAGS'])
    log=run(3,'cargo','test','--offline','--locked','--release','--message-format=json-render-diagnostics','--target-dir',work/'integrated-target',
            '-p','exact-plan','-p','exact-plan-observe','--','--show-output',cwd=dest)
    Path('integrated.log').write_text(log)
    Path('adapter-libs.json').write_text(json.dumps(libraries(log)))
    dependent=log.rsplit('Running unittests src/lib.rs',1)[-1].split('Doc-tests')[0]
    assert 'K value projection ran' in dependent and '3 passed; 0 failed' in dependent
    receipt['rungs']['3'][-1]['dependent_projection']=True
    totals=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
    assert totals and 'state_schema_is_deterministic_on_empty_plan' in log
    for test in ['page_bridge','shape_bridge','shared_bridge']:
        assert 'test '+test+' ... ok' in log
    receipt['rungs']['3'][-1].update(owner='PlanValuesStore',bridge=3, unmodified=sum(int(p) for p,_ in totals)-3)
    receipt['rungs']['3'][-1].update(passed=sum(int(p) for p,_ in totals),ignored=sum(int(i) for _,i in totals))

def native(full):
    build('values',full)
    run(1,'python3',src.parent/'oracle/records.py',work/'values.lsrk')
    info=json.loads(Path('imports.json').read_text())
    assert info['page']==0 and {'PlanPage','PlanValue'}<=set(info['used'])
    receipt['imports']=['PlanValuesSlot', *info['used']]
    imported=Path('imported.lsrk').read_text()
    slot=join('slots')
    assert imported.count(slot)==1
    with open('fields.lsrk','a') as f:
        f.write('\n'+slot)
    imported=imported.replace(slot,'').replace('import Plan','import PlanValuesSlot, Plan',1)
    build('imported',imported)
    # Native owner generation needs a standalone module.
    held=full+join('oracle/adapter/owner')
    receipt['audit']['owner']=audit(held)
    Path('held.lsrk').write_text(held)
    run(1,laser,'build','held.lsrk','--release','--lean','--owner','PlanValuesStore',
        '--emit-abi','heldabi','--static-lib','libheld.a')

def main():
    global reference
    if rust_tree:
        log=run(2,'cargo','build','--release','--offline','--locked','--message-format=json-render-diagnostics','-p','exact-plan',cwd=rust_tree)
        reference=libraries(log)
    base=['../types','../entry','../vendor/base/text','../reader']
    page=join(*base,'scalar','page','fields')
    order=[p.removesuffix('.lsrk') for p in (src/'order').read_text().split()]
    assert set(order)=={p.stem for p in src.glob('*.lsrk')}
    lead=base+['../writer','../debug','../pool']
    core=join(*lead,*order[:order.index('shape')])
    full=join(*lead,*order)
    receipt['audit']={'page':audit(page,True),'wire':audit(core),'values':audit(full)}
    declarations=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum) (\w+)',full)
    assert len(declarations)==len(set(declarations))
    assert not set(re.findall(r'\b((?:plan_|num_|base_)\w+)\(',full))-set(declarations)
    if mode==['build']:
        build('page',page)
        run(1,laser,'verify','page.lsrk','--target=wasm32','--lean','--json')
        run(1,laser,'build','page.lsrk','--target=wasm32','--release','--lean','-o','page.wasm')
        build('wire',core)
        native(full)
        receipt['ok']=True
        return
    if mode==['ownerbench']:
        # Use the exact adapter and Rust artifacts that passed the group gate.
        gate=json.loads((work/'evidence.json').read_text())
        assert gate['ok'] and gate['rungs']['3'][-1]['owner']=='PlanValuesStore'
        assert (work/'held.lsrk').read_text()==full+join('oracle/adapter/owner')
        libs=[Path(x) for x in json.loads(Path('adapter-libs.json').read_text())]
        deps=sorted({str(x.parent) for x in libs})
        candidates=[x for x in libs if x.match('libexact_plan-*.rlib')]
        assert len(candidates)==1,candidates
        print(rust('ownerbench','--extern','projected='+str(candidates[0]),
                   '--extern','plan_values_k='+str(work/'libplan_values_k.rlib'),
                   '-Ldependency='+str(work),*['-Ldependency='+p for p in deps]))
        return
    if sys.argv[1:]==['bench']:
        build('page',page)
        env['PLAN_BINDINGS']=str(work/'pageabi/page.rs')
        print(rust('bench','-L.','-lstatic=page'))
        build('wire',core)
        env['PLAN_BINDINGS']=str(work/'wireabi/wire.rs')
        print(rust('wirebench','-L.','-lstatic=wire'))
        build('values',full)
        env['PLAN_BINDINGS']=str(work/'valuesabi/values.rs')
        print(rust('pathbench','-L.','-lstatic=values'))
        return
    rust('harvest')
    page_test=replay('page',page,290)
    names=batches('names',page+join('oracle/names'),'plan_values_names')
    mutate('names',names,[('source','b"exactPage"','b"wrongPage"'),('name','iframePartition','iframePartitioN')])
    build('page',page)
    mutate('page',page_test,[('override','(page.bits&32768)','(page.bits&1)'),('mask','bits&0xffff7fff','bits&0xffffffff'),('field','(b&8192)!=0','(b&4096)!=0'),('tier','high\\x00mid','high\\x00bad')])
    run(1,laser,'verify','page.lsrk','--target=wasm32','--lean','--json')
    run(1,laser,'build','page.lsrk','--target=wasm32','--release','--lean','-o','page.wasm')
    assert int(run(2,'node',src/'oracle/page.js'))==290
    receipt['rungs']['2'][-1]['matched']=290
    build('wire',core)
    rust('codec')
    rust('texts')
    tests=core+join('oracle/codec','oracle/store')
    codec=batches('codec',tests,'plan_values_codecs')
    batches('utf',core+join('oracle/codec'),'plan_values_codecs')
    texts=batches('texts',core+join('oracle/codec','oracle/texts'),'plan_values_texts')
    mutate('texts',texts,[('inline','s.len<=PLAN_INLINE_CAP: return plan_values_inline(s)\n\treturn plan_values_text_block(edit slots:, edit cells:, s:)\n\nfn plan_value_text_len','s.len<PLAN_INLINE_CAP: return plan_values_inline(s)\n\treturn plan_values_text_block(edit slots:, edit cells:, s:)\n\nfn plan_value_text_len'),('hash','return h|1','return h|3')])
    mutate('codec',codec,[
        ('object_boundary','f.count>32','f.count>=32'),
        ('string_boundary','plan_value_text_len(slots:, v:)>24','plan_value_text_len(slots:, v:)>=24'),
        ('string_slot','if size==4096: index=index>>1','if size==4096: index=index>>2')])
    mutate('codec',codec,[('budget','if budget.nodes==0','if budget.nodes<=1'),('depth','frames.len>PLAN_MAX_VALUE_DEPTH','frames.len>=PLAN_MAX_VALUE_DEPTH'),('canonical','if t==4: return 3','if t==4: return 4'),('cache','budget.objects<64','budget.objects<8192'),('string_cache','budget.strings<64','budget.strings<4096')])
    mutate('values',tests,[('child_limit','if src.len>remaining','if src.len>=remaining'),('writer_limit','if dst.len-mark>remaining','if dst.len-mark>=remaining'),('ref_limit','s.refs==0xffffffffffffffff: return false','s.refs==0xffffffffffffffff: return true'),('retire','if s.generation!=PLAN_NONE','if s.generation!=0'),('generation','old.generation+=1','old.generation+=0'),('retain','s.refs+=1','s.refs+=2'),('rollback','return plan_writer_rollback(edit dst:, mark:)\n\nfn plan_value_to_bytes','return false\n\nfn plan_value_to_bytes')])
    native(full)
    rust('holds')
    hold=batches('holds',full+join('oracle/codec','oracle/holds'),'plan_values_holds')
    mutate('holds',hold,[
        ('projection','projection[i]=plan_value_text(slots:, cells:, v: text, i:)','projection[i]=0'),
        ('extent','if published>available','if published>=available'),
        ('action','if code==2: return PlanValuesAction.Count','if code==2: return PlanValuesAction.Reject'),
        ('ordering','return plan_str_cmp(slots:, cells:, a:, b:)\n\n@export_abi','return 0\n\n@export_abi'),
        ('pointer','return plan_str_ptr_eq(a:, b:)','return true'),
        ('items_loan','return as_u64(it.back-it.front)','return 0')])

    rust('variants')
    equality=batches('equality',full+join('oracle/equality'),'plan_values_equalities')
    mutate('equality',equality,[
        ('number_equality','f64_from_bits(x.payload)!=f64_from_bits(y.payload)','x.payload!=y.payload')])
    variant=batches('variants',full+join('oracle/codec','oracle/variants'),'plan_values_variants')
    mutate('variants',variant,[
        ('false','if t==1 and plan_value_as_bool(v): x=1','if t==1: x=1'),
        ('scalar_bits','if t==0: x=v.payload','if t==0: x=0'),
        ('bad_bool','if tag==1 and payload<=1','if tag==1 and payload<=2'),
        ('inline_len','if t==3: x=as_u64(plan_values_len(v))','if t==3: x=0'),
        ('same','return plan_value_same_str(a:, b:)','return false'),
        ('option','result=plan_value_some(edit slots:, edit cells:, child: root)','result=plan_value_none()'),
        ('record','if kind==7: result=plan_value_record','if kind==7: result=plan_value_list'),
        ('arity','return (as_u64(tag)<<32)|as_u64(span.len)','return as_u64(tag)<<32')])
    rust('shapes')
    for op in ['field','typed','conforms','mismatch']:
        assert run(2,'./shapes',op).strip()=='bounds panic'
    controls=full+join('oracle/codec','oracle/controls')
    audit(controls)
    Path('controls.lsrk').write_text(controls)
    run(2,laser,'test','controls.lsrk','--json')
    mutate('values',controls,[
        ('inline_output','dst[i]=plan_values_byte(v:, i:)\n\treturn plan_value_str_identity(v)','dst[i]=0\n\treturn plan_value_str_identity(v)'),
        ('cancel','let dropped=plan_value_release(edit slots:, cells:, v: stack.at(i))','let dropped=true'),
        ('type_refusal','if op==4: return PLAN_NONE-1','if op==4: return PLAN_NONE'),
        ('status','status[1]=99','status[1]=0')])
    typed=full+join('oracle/codec','oracle/shape')
    shape=batches('shape',typed,'plan_values_shapes')
    display=batches('display',typed,'plan_values_displays')
    traits=batches('traits',typed,'plan_values_traits')
    items=batches('items',typed,'plan_values_items')
    mutate('traits',traits,[('debug_page','b"background: "','b"foreground: "')])
    mutate('items',items,[('debug_items','bare: true, edit dst:)','bare: false, edit dst:)')])
    mutate('shape',shape,[
        ('finite','not finite or plan_values_finite(v.payload)','plan_values_finite(v.payload)'),
        ('maximum','span.len>limit','span.len>=limit'),
        ('field_index','return i\n\treturn PLAN_NONE\n\nfn plan_values_member','return 0\n\treturn PLAN_NONE\n\nfn plan_values_member'),
        ('path','b" answered"','b" answer"'),
        ('truncate','chars==40','chars==39'),
        ('enum','if n==0: return true\n\tfor i in 0..<n:\n\t\tlet field=fields','if n==0: return false\n\tfor i in 0..<n:\n\t\tlet field=fields')])
    mutate('display',display,[
        ('json_zero','if (bits<<1)==0: return dst.push(48)','if (bits<<1)==0: return dst.push(49)'),
        ('pretty','s: b"    "): return false','s: b"   "): return false'),
        ('escape','if cp==9: return dst.push(116)','if cp==9: return dst.push(110)')])
    runtime=json.loads(run(2,'python3',src/'oracle/replay.py','--trace'))
    receipt['runtime']=runtime
    assert runtime['calls'] and not runtime['unreached'],runtime['unreached']
    integrate('held')
    receipt['files']={'plan/src/page.rs':3,'plan/src/shared.rs':3,'plan/src/value.rs':3,'plan/src/mismatch.rs':3}

def compare_receipt():
    path=src/'evidence.json'
    if not path.exists():
        return
    prior=json.loads(path.read_text())
    def sites(r):
        return [(x['command'],x['approved'],x['sites'],x['residual'])
                for x in r['rungs']['1'] if 'approved' in x]
    changed=[k for k in ['audit','vectors','runtime','mutations','files','rustc','exact3_pin']
             if receipt.get(k)!=prior.get(k)]
    if sites(receipt)!=sites(prior):
        changed.append('Lean counts')
    if changed:
        print('WARNING: committed evidence differs for '+', '.join(changed)+'. See fresh scratch receipt.',flush=True)
    if prior.get('compiler_pin')!=receipt['compiler_pin']:
        raise RuntimeError('committed compiler revision is stale')

try:
    if mode:
        main()
    else:
        # Two mutation workers and at most two parallel Cargo jobs.
        with ThreadPoolExecutor(max_workers=1) as pool:
            sampling=pool.submit(sample,src,work)
            main()
            receipt['mutations']=sampling.result()
        compare_receipt()
        receipt['ok']=True
finally:
    if not mode or mode==['build']:
        assert receipt['compiler_pin']==compiler_commit()
        assert receipt['compiler_sha256']==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
        data=json.dumps(receipt,indent=2)+'\n'
        (work/'evidence.json').write_text(data)
        print('Receipt',work/'evidence.json',flush=True)
        # The lead requests a new receipt by omitting the file in its disposable copy.
        if not mode and not (src/'evidence.json').exists():
            with (src/'evidence.json').open('x') as f: f.write(data)
