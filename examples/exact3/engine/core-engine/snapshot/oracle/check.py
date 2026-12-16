from deps import dep, join_fragments
import entries
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import subprocess
import sys

root = Path.cwd()
rust = Path(os.environ["RUST_TREE"]).resolve()
work = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
# Separate archives when the older compiler's Cargo comparison is still linking.
abi = Path(os.environ.get('CE_SNAPSHOT_ABI',work/'abi')).resolve()
os.environ['SNAPSHOT_ABI']=str(abi)
abi.mkdir(exist_ok=True)
mode = sys.argv[1] if len(sys.argv) > 1 else "all"
ref = rust / 'engine/core-engine/src/style_snapshot'
vectors = Path('oracle/vectors.jsonl')


def run(*args, cwd=root, reject=False):
    if args[:2]==(laser,'test'):
        args=(*args,'--native-timeout-ms','3600000')
    p = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    if reject and p.returncode == 1 and "invalidated" not in p.stdout+p.stderr:
        failure = re.search(r"FAIL (test_ce_\w+)", p.stdout+p.stderr)
        if failure:
            return failure[1]
    if p.returncode or reject:
        print((p.stdout+p.stderr)[-3500:])
        raise RuntimeError(f"unexpected exit {p.returncode} from {args[:3]}")
    return p.stdout


def harvest(two=None):
    # Link the unmodified engine. Include the private reference module
    # separately for observations that its public API doesn't expose.
    src = work/'stock'
    src.mkdir(exist_ok=True)
    from trace import inputs
    inputs(src,ref)
    shutil.copy('oracle/scope.rs',src/'scope.rs')
    shutil.copy(ref.parent/'development/tests.rs',src/'development.rs')
    shutil.copy('oracle/events.rs',src/'events.rs')
    for name in ('index.rs','mod.rs','helpers.rs'):
        shutil.copy(ref/name, src/name)
    with (src/'helpers.rs').open('a') as f:
        print('pub(super) fn parse_for_oracle(s:&str)->Option<Vec<String>>{parse_core_row_keys(s)}',file=f)
    with (src/'index.rs').open('a') as f:
        print('pub(super) fn detect_for_oracle(p:&Plan,c:Code,f:&[bool])->Option<PkFind>{detect_pk_find(p,c,f)}',file=f)
        print('pub(super) fn constant_for_oracle(p:&Plan)->bool{compute_const_derive(p,0,&mut [false],&mut [0])}',file=f)
    for name in ('packed.rs','generated.rs','harvest.rs' ,'rows.rs','extra.rs','viewport.rs'):
        shutil.copy(Path('oracle')/name,src/name)
    cmd = ['cargo','test','--lib','--no-run','--offline','--locked','-p','exact-core-engine',
           '--features','development','--message-format=json']
    log = run(*cmd,cwd=rust)
    libs = {}
    dirs = set()
    for line in log.splitlines():
        item = json.loads(line)
        for f in item.get('filenames',[]):
            dirs.add(Path(f).parent)
            if f.endswith('.rlib'):
                libs[item['target']['name']]=f
    deps = ['exact_core_engine','contract','exact_plan','exact_core_eval','serde_json','exact_plan_analysis','exact_core','exact_num','exact_engine_api','exact_kernel_style','exact_core_route','exact_plan_kernel_helpers','exact_core_plan','exact_route']
    args=['--edition=2021',
        *[v for d in dirs for v in ('-L',d)],
        *[v for d in deps for v in ('--extern',d+'='+libs[d])]]
    if two is not None:
        run('rustc','-O',src/'generated.rs','-o',src/'generated',*args,'-L',abi,
            *['-lstatic=snapshot_'+part for part in ('helpers','index','code','viewport')])
        two['generated']=json.loads(run(src/'generated'))
        print(two['generated'])
        two['commands']+=['rustc -O generated.rs with stock cargo artifacts and K archives','stock/generated']
        if mode=='generated':
            return
    run('rustc',src/'harvest.rs','-o',src/'harvest',*args)
    data = run(src/'harvest',cwd=ref.parents[1])
    if mode == 'harvest':
        vectors.write_text(data)
    assert data == vectors.read_text(), 'stock vectors changed'
    return ' '.join(cmd)


def literal(data):
    if isinstance(data, list):
        data = struct.pack('<'+'I'*len(data),*data)
    if isinstance(data, str):
        data = data.encode()
    if isinstance(data, bytes):
        return 'b"'+''.join(f'\\x{c:02x}' for c in data)+'"'
    return str(data)


parts='index code helpers viewport builder harness snapshot mount'.split()


def source(part):
    types=Path(os.environ.get('CE_TYPES','../types.lsrk'))
    if part in ('mount','joined'):
        def flatten(body):
            return re.sub(r'^from .+ import .+\n','',body,flags=re.M)
        providers='\n'.join(flatten((types.parent/'shared'/name).read_text()) for name in
                            ['frames.lsrk','views.lsrk','projection_store.lsrk','evaluation.lsrk','scope_cache.lsrk'])
        providers=providers.replace('pub fn ','fn ')
        mount=flatten(Path('mount.lsrk').read_text())
    if part=='mount':
        scope=Path('snapshot.lsrk').read_text().replace('@export_abi\n','').replace('pub fn ','fn ')
        return '\n'.join([types.read_text(),providers,scope,mount])
    if part=='joined':
        files,fragments=join_fragments()
        assert Path('join.list').read_text().splitlines()==files+[n+'.lsrk' for n in parts]
        for path,body in fragments.items():
            assert Path(path).read_text()==body.rstrip()+'\n'
        # Deduplicate base UTF-8, preserving the plan-analysis reader.
        vp=dep('viewport')
        prefix=vp[:vp.index('// Common currency')]
        assert dep('helpers').startswith(prefix)
        deps=dep('helpers')+vp[len(prefix):]+dep('code')
        joined=(deps.replace('@export_abi\n','').replace('pub fn ','fn ')+
                '\n'+types.read_text()+'\n'+providers+'\n'+
                '\n'.join(Path(name+'.lsrk').read_text() for name in parts if name!='mount')+'\n'+mount)

        seen=set()
        for symbol in re.findall(r'^(?:pub )?(?:fn|const|record|sum|enum) (\w+)',joined,re.M):
            assert symbol not in seen, f'duplicate joined declaration {symbol}'
            seen.add(symbol)
        return joined

    return (dep(part).replace('@export_abi\n','').replace('pub fn ','fn ')+'\n'+Path(os.environ.get('CE_TYPES','../types.lsrk')).read_text()
            + '\n' + Path(part+'.lsrk').read_text())


def tests(part):
    text = Path('oracle/'+part+'_test.lsrk').read_text()
    text=Path('oracle/common.lsrk').read_text()+'\n'+text
    labels = {
        'mount':{'resource_scope':'inputs values opcodes'},
        'harness':{'dispatch':'live known by_name expected','landing':'live due expected'},
        'snapshot':{'resource_scope':'inputs values opcodes','scope':'f p b leaf expected root_depth','slots':'s o expected l reads','modes':'tuple data expected'},
        'builder':{'builder':'d r sub expected paths list region pairs'},
        'index':{'index':'n a data d e p'},
        'code':{'uncached':'raw expected error','cache':'raw requests expected','constants':'meta data flags','find':'raw flags expected result_steps','lookup':'data key result_id'},
        'viewport':{'candidate':'plan ty kind source names kinds vp initial default_bytes expected','viewport':'kind names kinds vp expected'},
        'helpers':{'keys':'address valid text ends','resources':'data expected flags'}
    }[part]
    blobs={'raw','names','kinds','vp'}
    if part=='viewport': blobs.update(['expected','plan','initial','default_bytes'])
    if part=='code': blobs.add('data')
    for i,line in enumerate(vectors.read_text().splitlines()):
        tag,*args=json.loads(line)
        if tag not in labels :
            continue
        assert len(args)==len(labels[tag].split()),tag
        params=', '.join(k+': '+literal(bytes(v) if k in blobs and tag!='lookup' else v) for k,v in zip(labels[tag].split(),args))
        text+=f'\npub fn test_ce_snapshot_{tag}_{i}() -> bool:\n\treturn ce_snapshot_replay_{tag}({params})\n'
    return text


def build(part):
    name='snapshot_'+part
    src=work/(name+'.lsrk')
    src.write_text(source(part))
    record={}
    for arch in ['native64','wasm32']:
        opts=['--lean','--target='+arch]
        info=json.loads(run(laser,'verify',src,*opts,'--json'))
        assert info['ok'] and info['lean_certify_ok'] and info['verification_mode']=='lean4'
        count=info['lean_approved_sites']
        record[arch]=dict(approved=count,residual=info['lean_total_sites']-count)
        dest=['-o',work/(name+'.wasm'),'--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576'] if arch=='wasm32' else [
            '--emit-abi',abi,'--static-lib',abi/('lib'+name+'.a')]
        if part=='mount' and arch=='native64':
            opts=['--lean','--owner','CeSnapshotMount']
        run(laser,'build',src,*opts,'--release',*dest)
    print(part,record)
    return record


mutations={
    'mount':[('skip tail','return ce_tail_read(edit rows:tails,index:id,part:,no:2,none:4)','return 0'),
             ('skip eval begin','pk:,scratch:2','pk:0,scratch:2'),
             ('replace eval result','dst[3]=job.answer','dst[3]=job.program'),
             ('nested reads','if inner: scope=ce_eval_inner(scope)','if not inner: scope=ce_eval_inner(scope)'),
             ('discard local steps','program:handle)','program:1)'),
             ('wrong cache','dst[1]=result.handle','dst[1]=result.cache'),
             ('wrong slot tail','dst[0]=link.prev','dst[0]=head'),
             ('skip operation','return ce_builder_op(builder:builders.at(0),edit ops:,handle:)','return true'),
             ('replace operation','dst[i]=ops.at(delivered+i)','dst[i]=ops.at(i)'),
             ('discard typed key','keys[left]=f.key_value','keys[left]=f.key_text'),
             ('skip token insert','return ce_token_put(edit views:,edit tokens:,id:,style:,names:span,text:)','return true'),
             ('wrong reverse mapping','return as_i64(node)','return as_i64(view)')],
    'snapshot':[('lexical depth','if tag!=3 and key==depth','if tag==3 and key==depth'),('plan identity','if same_plan and constant:', 'if constant:'),('tracking','loads[p+2]!=0','loads[p+2]==0'),('modes','value%n','value/n'),('pairing','claimed[j]!=0','claimed[j]==0')],
    'harness':[('ended session','if session and not mounted','if not session and not mounted'),('queue stall','if state[7]==1','if state[7]==0')],
    'builder':[('view parent','sites[at+1]=parent','sites[at+1]=0'),('list cap','take>32: return 32','take>32: return 31'),('match arm','subject==3:','subject==4:')],
    'helpers':[('scalar type','if not present or not utf8','if not present and not utf8'),('row keys','if prefix==47','if prefix==46'),
               ('negative zero','if bits==0x8000000000000000','if bits==0'),
               ('placeholders','if link==0: value','if link==1: value')],
    'viewport':[('initial','if initial.len!=0:', 'if initial.len==0:'),('accessibility','if kinds[i]==1','if kinds[i]==2'),
                ('segments','dst, p:, v: 6)','dst, p:, v: 5)')],
    'code':[('step cache','directory[i*4]==offset','directory[i*4]!=offset'),('constant derives','meta[pos]!=0','meta[pos]==0'),
            ('find shape','raw[target+1]!=24','raw[target+1]!=25'),
            ('first hit','if keys[id-1]==key: return id\n','if keys[id-1]==key: return 0\n')],
    'index' :[('stable ties','+4]<=order','+4]<order'),
                    ('first each','each[parent-1]==0','each[parent-1]!=0')]}


mutations['code'] += [
    ('uncached errors','b"invalid roster operand"','b"invalid roster operand!"'),
    ('program selection','tag!=2 and tag!=4','tag==2 and tag!=4'),
    ('directory equality','entries[p+1]==right: return entries[p+2]','entries[p+1]!=right: return entries[p+2]'),
    ('field interning','keys[i]=id','keys[i]=0')]
mutations['harness'] += [
    ('navigation record','operation==8: request=11','operation==8: request=10'),
    ('clock journal','ack==4 or ack==6','ack==4 or ack==5'),
    ('deferred head','if deferred: return 3','if deferred: return 4')]
mutations['builder'] += [
    ('mode pass','rows[2*i+1]==mode_id','rows[2*i+1]!=mode_id'),
    ('token fallback','if authored: return 5','if authored: return 6'),
    ('mode reset','tuple!=parent and not written','tuple==parent and not written'),
    ('key fallback','48+remaining%10','49+remaining%10')]
mutations['snapshot'] += [
    ('resource reads','op=52+part','op=51+part'),
    ('failure state','if not settled and not failed','if not settled or not failed'),
    ('mutation failure','if present and not none: return 1','if present or not none: return 1'),
    ('root name','if roots and rows[p]!=0','if roots and rows[p]==0')]


# Round two. The checked u32 guard must trap in the mutant, not in K.
mutations['index'] += [
    ('A3 last single child','while i<size/2:', 'while i<(size-1)/2:'),
    ('A10 narrowed directory sum','as_u64(nodes)+as_u64(arms)*2+2','as_u64(nodes+arms*2+2)')]
mutations['code'] += [
    ('A7 empty key','eq<=16:', 'eq<16:'),
    ('A8 decimal PC','divisor>detail:', 'divisor>=detail:'),
    ('A9 last record','id==0 or id>keys.len: return 0','id==0 or id>=keys.len: return 0')]


# Reproduce each independent audit fault in the regular check.
mutations['helpers'].append(('decimal key length','n=n*10','n=n*16'))
mutations['index'] += [
    ('last arm','limit=nodes+arms+1','limit=nodes+arms'),
    ('last Each wins','if each[parent-1]==0: each[parent-1]=id+1','each[parent-1]=id+1')]
mutations['code'] += [
    ('cache length','directory[i*4]==offset and directory[i*4+1]==length','directory[i*4]==offset'),
    ('key return','(as_u64(key.len)<<32)|40','(as_u64(key.len)<<32)|36')]
mutations['harness'].append(('attempt exhaustion','if state[1]==4294967295: return 1',''))


def skip_entries(code):
    # Negative control at the actual ABI boundary. Every exported entry
    # returns immediately, without computing results or filling outputs.
    def stub(m):
        return m[1]+'\treturn '+('false' if m[2]=='bool' else '0')+'\n'
    if 'owner CeSnapshotMount:' in code:
        def omit(m):
            return m[1]+'\t\treturn '+dict(bool='false',f64='0.0').get(m[2],'0')+'\n'
        return re.sub(r'(?m)^(\tfn [^\n]+ -> (\w+):\n)(?:\t\t[^\n]*\n)+',omit,code)
    skipped,count=re.subn(r'(?m)^(@export_abi\npub fn [^\n]+ -> (\w+):\n)(?:\t[^\n]*\n)+',stub,code)
    assert count==code.count('@export_abi') and count>0
    return skipped


def build_wasm(src):
    wasm=src.with_suffix('.wasm')
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm,
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    return wasm


def wasm_tests(src):
    return int(run('node','oracle/wasm.js',build_wasm(src)))


def refusal(src):
    # Stop at the first failing replay, never at a compiler or harness error.
    wasm = build_wasm(src)
    result = subprocess.run(['node','oracle/wasm.js',wasm],capture_output=True,text=True)
    if result.returncode:
        failed = re.search(r'AssertionError \[ERR_ASSERTION\]: laser_(test_ce_\w+)',result.stderr)
        if failed:
            return 'wasm32 '+failed[1]
        if 'RuntimeError:' not in result.stderr:
            raise RuntimeError(result.stderr)
    return 'native '+run(laser,'test',src,reject=True)


def replay(part):
    src=work/('replay_'+part+'.lsrk')
    code=source(part)
    cases=tests(part)
    src.write_text(code+cases)
    out=run(laser,'test',src)
    assert 'invalidated' not in out and str(src) in out and '3-arm parity' in out
    print(out.strip())
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',out).groups())
    assert a==b==len(re.findall(r'(?m)^pub fn test_\w+\(\)', cases)) and a>0
    assert wasm_tests(src)==a
    controls=entries.exercise(part,code,cases,work,build_wasm,run)
    assert controls['cases']==a
    # Keep the part-wide bypass in addition to each independent omission.
    mutant=work/('fault_'+part+'.lsrk')
    mutant.write_text(skip_entries(code)+cases)
    failures={'skip K entries':refusal(mutant)}
    for label,before,after in mutations[part]:
        assert code.count(before)==1, label
        mutant.write_text(code.replace(before,after)+cases)
        failures[label]=refusal(mutant)
        print(part,label,failures[label])
    return dict(passed=a,wasm=a,refused=list(failures),witnesses=failures,entry_controls=controls)


def integrate():
    from adapter.run import integrated
    result=integrated(rust,work,abi,parts)
    (work/'integration.json').write_text(json.dumps(result,indent=2)+'\n')
    return result


def verify_base():
    newest=max(p for p in Path('../../../base/snapshot').iterdir() if p.name.isdecimal())
    copies=sorted(Path('vendor/base').glob('*/*.lsrk'))
    assert copies
    for path in copies:
        assert path.read_bytes()==(newest/path.name).read_bytes(), f'refresh {path} from {newest}'
    print('base',newest.name, [p.name for p in copies], 'byte-identical')
    return dict(snapshot=newest.name, files=[p.name for p in copies])


def run_part(part, mode):
    directory=Path(os.environ.get('KMUTATE_ROOT',work))
    src=directory/('mutant_'+part+'.lsrk')
    code=source(part)+tests(part)
    if part=='mount' and os.environ.get('KMUTATE_ROOT'):
        from adapter.refusal import refuse_second
        code=refuse_second(code)
    src.write_text(code)
    if mode=='fast':
        # Drive the same cases in a fresh wasm instance for each
        # mutant. The regular replay also runs all three native arms.
        assert wasm_tests(src)>0
    else:
        print(run(laser,'test',src))
    return


def main():
    if mode not in ('test','fast'):
        base=verify_base()
    if mode=='generated':
        return harvest({'commands':[]})
    if mode=='harvest':
        harvest()
        return
    if mode=='joined':
        build('joined')
        return
    if mode=='adapter':
        if not integrate()['comparison_passed']:
            raise SystemExit(1)
        return
    if mode=='mutate':
        selected=sys.argv[2:]
        if not selected or not set(selected)<=set(parts):
            raise SystemExit('name each changed part to sweep')
        subprocess.run(['bash','oracle/mutate.sh',*selected],check=True)
        return
    if mode not in ('k','bench','test','fast','part','replay','all','differential'):
        raise SystemExit('unknown check mode '+mode)
    if mode=='part':
        print(replay(sys.argv[2]))
        return
    if mode in ('test','fast'):
        return run_part(sys.argv[2],mode)
    if mode=='bench':
        build('index')
        run('rustc','-O','--edition=2021','oracle/bench.rs','-L',abi,
            '-lstatic=snapshot_index','-o',work/'bench')
        print(run(work/'bench'))
        return
    one={'base':base,'commands':['laser verify snapshot_PART.lsrk --lean --target=ARCH --json',
                     'laser build snapshot_PART.lsrk --lean --target=ARCH --release (native ABI archive or wasm)',
                     'laser build snapshot_mount.lsrk --lean --owner CeSnapshotMount --release --emit-abi abi --static-lib abi/libsnapshot_mount.a']}
    two={'commands':['laser test replay_PART.lsrk --native-timeout-ms 3600000',
                     'node oracle/entries.js entries_PART.wasm NAMES (one omission at a time)',
                     'node oracle/wasm.js fault_PART.wasm (laser test on survivors and unclassified traps)',
                     'laser build replay_PART.lsrk --lean --target=wasm32 --release --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576',
                     'node oracle/wasm.js replay_PART.wasm']}
    for part in parts:
        one[part]=build(part)
        if mode!='k':
            two[part]=replay(part)
    one['joined']=build('joined')
    if mode in ('k','replay'):
        return
    two['commands'] += [harvest(two),'rustc --edition=2021 harvest.rs with cargo artifacts','stock/harvest']
    digest=hashlib.sha256()
    for row in csv.DictReader(open('coverage.csv')):
        data=(rust/row['rust_path']).read_bytes()
        assert data.count(b'\n')==int(row['rust_lines'])
        digest.update(data)
    two['total']=sum(two[name]['passed'] for name in parts)
    two['wasm_total']=sum(two[name]['wasm'] for name in parts)
    two['mutations_refused']=sum(len(two[name]['refused']) for name in parts)
    two['entries_tested']=sum(two[name]['entry_controls']['entries'] for name in parts)
    two['entries_refused']=sum(len(two[name]['entry_controls']['refused']) for name in parts)
    pin=Path(os.environ.get('KPORT','..'))/'exact3-pin'
    report=dict(k_sha256=hashlib.sha256(source('joined').encode()).hexdigest(),
                vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
                host=platform.platform(),rustc=run('rustc','--version').strip(),
                compiler=re.search(r'git=([0-9a-f]{40})',run(laser,'--version'))[1],
                exact3=pin.read_text().strip() if pin.exists() else run('git','rev-parse','HEAD',cwd=rust).strip(),
                source_sha256=digest.hexdigest(),vectors=len(vectors.read_text().splitlines()),
                rungs={1:one,2:two})
    import sweeps
    two['sampled_mutations']=sweeps.verify(sys.modules[__name__],report['compiler'])
    evidence=Path('evidence.json')
    evidence.write_text(json.dumps(report,indent=2)+'\n')
    if mode=='all':
        report['rungs'][3]=integrate()
        evidence.write_text(json.dumps(report,indent=2)+'\n')
        if not report['rungs'][3]['comparison_passed']:
            raise SystemExit('Integrated results differ from stock. See rung 3 in evidence.json.')

        if not report['rungs'][3]['passed']:
            print('Integration agrees with stock failures. Rung 3 remains unclaimed.')


if __name__=='__main__':
    main()
