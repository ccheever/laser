"""Rebuild the Rust reference, compare committed vectors, verify and replay K."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import test_report, join, carried_tests, site_tests, publication_tests, stock_rows, stock_tests
from adapter.run import integrated
import csv, hashlib, json, os, platform, re, subprocess, sys

scratch = Path(os.environ['TMPDIR'])
rust = Path(os.environ['RUST_TREE']).resolve()
src = rust / 'engine/core-engine/src'
abi = scratch / 'abi'
laser = os.environ['LASER']
commands = []
stack=['--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576']
evidence = dict(host=platform.platform(), commands=commands, rungs={}, passed=False)


def run(*cmd, cwd=None, reject=False):
    args = ' '.join(map(str, cmd))
    for a, b in [(laser, 'laser'), (os.getenv('KPORT','.')+'/compiler-pin', '$KPORT/compiler-pin'), (str(scratch), '$TMPDIR'), (str(rust), '$RUST_TREE'),
                 (os.environ['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR')]:
        args = args.replace(a, b)
    commands.append(args if not args.startswith('rustc -O') else 'rustc -O oracle/reference.rs (see compile_reference)')
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if cmd[0]==laser and cmd[1]=='test':
        count,failed=test_report.read(p,cmd[2])
        if bool(failed)!=reject:
            raise RuntimeError('unexpected K test results: '+str(failed))
        return count
    assert not reject
    if p.returncode:
        print((p.stdout + p.stderr)[-3000:],flush=True)
        p.check_returncode()
    return p.stdout


def unicode_tables():
    for key,source in [('md','vendor/markdown/unicode.lsrk'),('base',join.text+'.lsrk')]:
        binary=scratch/(key+'_unicode')
        run('rustc','--edition=2021','-O','oracle/'+key+'_unicode.rs','-o',binary)
        output=run(binary)
        data=Path(source).read_text()
        if key=='base':
            data=''.join(line for line in data.splitlines(True) if line.startswith('const BASE_'))
        assert output==data,source
        evidence.setdefault('unicode',{})[key]=dict(scalars=0x110000-0x800,
            sha256=hashlib.sha256(output.encode()).hexdigest())


def compile_reference():
    artifacts = run('cargo', 'build', '--locked', '--offline', '-p', 'exact-core-engine',
                    '--message-format=json', cwd=rust)
    from adapter import scene
    scene.declarations(map(json.loads,artifacts.splitlines()),scratch)
    paths = {}
    search = set()
    for line in artifacts.splitlines():
        obj = json.loads(line)
        for f in obj.get('filenames', []):
            if f.endswith(('.rlib','.so','.dylib')):
                paths[obj['target']['name']] = Path(f)
                search.add(Path(f).parent)
    code = (src/'carried.rs').read_text()
    start = code.index('fn video_flags(')
    original = scratch/'original.rs'
    original.write_text(code[start:code.index('\n}', start)+2])
    cases = scratch/'cases.rs'
    cases.write_text((src/'carried/video_tests.rs').read_text().removeprefix('#[test]\n'))
    os.environ.update(CE_ORIGINAL=str(original), CE_CASES=str(cases), CE_BINDINGS=str(abi/'fields.rs'))
    sites = scratch/'sites.rs'
    sites.write_text((src/'sites.rs').read_text().replace('//!','//'))
    os.environ['CE_SITES']=str(sites)
    helpers=scratch/'helpers.rs'
    h=(src/'publication_helpers.rs').read_text()
    helpers.write_text(h[h.index('pub(super) fn editor_flags'):])
    os.environ['CE_HELPERS']=str(helpers)
    os.environ['CE_MARKDOWN']=str(scratch/'markdown.rs')
    md_body=Path('oracle/adapter/markdown.rs').read_text()
    test_body=md_body.replace('const PAGE: usize = 8 * 1024 * 1024;', 'const PAGE: usize = 64;')
    assert test_body!=md_body
    (scratch/'markdown.rs').write_text('fn adapted(text: &str) -> String {\n'+md_body+
        '}\nfn paged_text(text: &str) -> String {\n'+test_body+'}\n')
    import extract
    carried=scratch/'carried.rs'
    carried.write_text(extract.carried(code))
    os.environ['CE_CARRIED']=str(carried)
    start=code.index('pub(super) fn sanitize_range_value(')
    sanitize=scratch/'sanitize.rs'
    sanitize.write_text(code[start:code.index('\n}',start)+2])
    os.environ['CE_SANITIZE']=str(sanitize)
    run('rustc','--edition=2021','-O','--cfg','exact_core_no_std','oracle/math.rs',
        '--extern',f'exact_libm={paths["libm"]}','-o',scratch/'math')
    deps = ['exact_stdlib','exact_plan','exact_markdown','exact_schema','exact_scene','exact_core_layout','exact_core_engine','exact_core','exact_core_plan','exact_engine_api']
    run('rustc', '-O', '-Cdebug-assertions=yes', '-Coverflow-checks=no', '--edition=2021', '-Awarnings', 'oracle/reference.rs',
        '-L', abi, '-lstatic=fields',
        *[a for d in sorted(search) for a in ('-L',d)],
        *[a for name in deps for a in ('--extern',f'{name}={paths[name]}')],
        '-o', scratch/'reference')


def generated():
    count=1_000_000
    report={}
    report['markdown_limits']=int(run(scratch/'reference','limits').strip())
    assert report['markdown_limits']==10+34**3
    timing=[]
    for line in run(scratch/'reference','generate',str(count)).splitlines():
        kind,n,*times=line.split()
        if times:
            host,ported=map(int,times)
            timing.append(dict(operation=kind,rows=int(n),rust_ns=host,k_ns=ported))
        else:
            report[kind]=int(n)
    assert report['rounds']>=count and report['unicode']==0x110000-0x800
    assert report['opcode_tags']==256 and timing
    report['scaling']=timing
    evidence['generated']=report
    print('grammar rounds',report['rounds'],flush=True)


def equal_bits(a,b):
    def nan(n):
        return (n & 0x7fffffffffffffff)>0x7ff0000000000000
    return a==b or (nan(int(a)) and nan(int(b)))


def check_math(actual):
    stats={key:dict(calls=0,differing=0,max_ulp=0) for key in ('range','floor','round')}
    observed=iter(run(scratch/'math',scratch/'vectors.tsv').splitlines())
    tests=[]
    converted=[]
    for row in actual.splitlines():
        if row.startswith('range\t'):
            while True:
                key,*bits=next(observed).split('\t')
                if key=='range':
                    std=row.split('\t')[-1]
                    value=bits[0]
                    if (int(value)&0x7fffffffffffffff)>0x7ff0000000000000:
                        value=str(0x7ff8000000000000)
                    row=row.rsplit('\t',1)[0]+'\t'+value
                else:
                    x,value,std=bits
                    condition=carried_tests.differs(f'base_{key}({x})',value)
                    tests.append(f'if {condition}: return false')
                stat=stats[key]
                stat['calls']+=1
                stat['differing']+=int(not equal_bits(value,std))
                stat['max_ulp']=max(stat['max_ulp'],0 if equal_bits(value,std) else abs(int(value)-int(std)))
                if key=='range': break
        converted.append(row)
    assert not list(observed)
    evidence['libm_vs_platform']=stats
    return '\n'.join(converted)+'\n',tests


def read(name):
    return Path(name+'.lsrk').read_text()+'\n'


def audit(code):
    from collections import Counter
    names=Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code,re.M))
    duplicates=[k for k,v in names.items() if v>1]
    assert not duplicates,duplicates
    return len(names)


def build(code):
    import snapshots
    evidence["base"] = snapshots.verify()
    evidence["providers"] = snapshots.providers()
    evidence['unique_symbols']=audit(code)
    path = scratch/'fields.lsrk'
    path.write_text(code)
    info = {}
    for target in ['native64','wasm32']:
        flags = ['--lean','--target='+target]
        stats = json.loads(run(laser,'verify',path,*flags,'--json'))
        assert stats['ok'] and stats['lean_certify_ok'] and stats['verification_mode']=='lean4'
        n = stats['lean_approved_sites']
        info[target] = dict(approved=n, residual=stats['lean_total_sites']-n)
        output = ['-o',scratch/'fields.wasm'] +stack if target=='wasm32' else [
            '--emit-abi',abi,'--static-lib',abi/'libfields.a']
        run(laser,'build',path,*flags,'--release',*output)
    evidence['rungs'][1] = info
    print(info, flush=True)


def video_tests(rows):
    tests = ''
    for i in range(0,len(rows),12):
        tests += f'\n@export_abi\npub fn test_ce_fields_video_{i}() -> bool:\n'
        for _,word,bundled,result in rows[i:i+12]:
            tests += f'\tif ce_fields_video_flags(columns:{word}, bundled:{bundled})!={result}: return false\n'
        tests += '\treturn true\n'
    return tests


def replay(name, code, tests, count, faults, quick=False):
    audit(code+tests)
    path = scratch/(name+('_quick' if quick else '_tests')+'.lsrk')
    path.write_text(code+tests)
    flags=['--json','--native-timeout-ms','3600000']
    a = run(laser,'test',path,*flags)
    if quick: return
    wasm = path.with_suffix('.wasm')
    run(laser,'build',path,'--lean','--release','--target=wasm32','-o',wasm,*stack)
    assert int(run('node','oracle/wasm.js',wasm))==a
    for old,new in faults:
        assert code.count(old)==1,old
        path.write_text(code.replace(old,new)+tests)
        run(laser,'test',path,*flags,reject=True)
    path.write_text(code+tests)
    entry = dict(tests=a, wasm_tests=a, vectors=count, refused=faults)
    evidence['rungs'].setdefault(2,{})[name]=entry
    print(name,entry,flush=True)


seeds={
    'carried':[('flags=flags|16','flags=flags|32'),('if b==58: return i==0','if b==58: return i!=0'),
               ('dst[first]=123','dst[first]=125'),('span.a<span.b','span.a<=span.b'),
               ('pool.eq_at(at,target)','not pool.eq_at(at,target)')],
    'controls':[('hi<=lo:', 'hi<lo:'),('hi=lo\n','hi=0.0\n'),
                ('snapped*1000000000.0)))/1000000000.0','snapped*100000000.0)))/100000000.0'),
                ('(kinds&64)!=0','(kinds&64)==0'),('million: f32=1000000.0','million: f32=100000.0')],
    'effects':[('if n>8: n=8','if n>7: n=7'),('eps: f32=0.000001','eps: f32=0.00001'),
               ('x>10000.0: return 10000.0','x>1000.0: return 1000.0'),('if c<=r:', 'if c<r:'),('(gap_tags&16)!=0','(gap_tags&16)==0'),
               ('entry[5]|(entry[6]<<1)','entry[6]|(entry[5]<<1)')],
    'projection':[('value<10000000000000000.0','value<=10000000000000000.0'),
                  ('payload=value[0]+%1','payload=value[0]+%2'),('key.len<4','key.len<5'),('dst[at]=101\n\tat+=1\n\tlet digits=base_digits','dst[at]=69\n\tat+=1\n\tlet digits=base_digits')],
    'markdown':[('return as_i64(used)','return as_i64(used)+1')],
    'sides':[('compared+=1','compared+=2'),('rows[p+2]=handle','rows[p+2]=0'),
             ('not before.eq_at(0,after)','before.eq_at(0,after)')]
}


def main(mode):
    video = read('video')
    if mode=='build':
        build(join.engine())
        return
    vectors = Path('oracle/vectors.tsv')
    if mode!='quick':
        evidence.update(rustc=run('rustc','--version').strip(), exact3=os.environ['EXACT3_PIN'],
                        compiler=os.getenv('K_PIN') or os.environ['LASER_PIN'],
                        binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
        files = list(csv.DictReader(open('coverage.csv')))
        digest = hashlib.sha256()
        for row in files:
            data = (rust/row['rust_path']).read_bytes()
            assert data.count(b'\n')==int(row['rust_lines'])
            digest.update(data)
        evidence['source_sha256'] = digest.hexdigest()
        assert digest.hexdigest()=='f8708af15f801729cc8c2d9367a8c78c2a60a9257f005c2c369670cd637474c3'
        build(join.engine())
        unicode_tables()
        compile_reference()
        if mode=='bench':
            print(run(scratch/'reference','bench'),end='')
            return
        actual = run(scratch/'reference')
        (scratch/'vectors.tsv').write_text(actual)
        actual,math_checks=check_math(actual)
        extra,command=stock_rows.harvest(rust,scratch)
        commands.append(command)
        evidence['stock_native_rows']=len(extra.splitlines())
        actual+=extra
        (scratch/'verified.tsv').write_text(actual)
        range_bits,grid_bits=map(int,run(scratch/'reference','zeros').split())
        assert not (range_bits&~192 or grid_bits&~48)
        policy={'range':range_bits,'points':grid_bits}
        evidence['zero_first_operand_bits']=policy
        expected=carried_tests.resolve_vectors(vectors.read_text(),policy)
        if actual!=expected:
            from difflib import unified_diff
            raise AssertionError('stale vectors\n'+'\n'.join(unified_diff(
                expected.splitlines(),actual.splitlines(),n=1))[:2400])
        generated()
        if mode=='generate':
            return
    if not mode:
        def integration():
            report=integrated(rust,scratch,abi)
            evidence['rungs'][3]=report
            return report
        task=pool.submit(integration)
    rows = list(csv.reader(vectors.open(), delimiter='\t'))
    for group in carried_tests.names:
        if mode!='quick' or sys.argv[-1]==group:
            tests,count=carried_tests.group_cases(rows,group)
            if group=='controls' and mode!='quick':
                tests+='\n@export_abi\npub fn test_ce_fields_libm() -> bool:\n\t'+'\n\t'.join(math_checks)+'\n\treturn true\n'
            replay(group,carried_tests.source(group),tests,count,seeds[group],mode=='quick')
            if mode=='quick': return
    pub_rows=[r for r in rows if r[0] in ('key','nav','fault','extent','sort','sitefacts')]
    if mode!='quick' or sys.argv[-1]=='publication':
        replay('publication',read('publication_helpers'),publication_tests.generate(pub_rows),len(pub_rows),
               [('if present: bits=2','if present: bits=1'),('key or back','key and back'),
                ('right+=left','right=left'),('current==code','current!=code'),
                ('if debug:', 'if not debug:'),('(select&65536)==0','(select&65536)!=0')],mode=='quick')
        if mode=='quick': return
    site_rows=[r for r in rows if r[0] in ('site','sha')]
    if mode!='quick' or sys.argv[-1]=='sites':
        replay('sites',join.sites,site_tests.generate(site_rows),len(site_rows),
               [('s[0]>8','s[0]>7'),('as_u64(data.len)+72)>>6','as_u64(data.len)+71)>>6'),('end-pos!=33','end-pos!=32'),
                ('if s[i]==92','if s[i]==93'),('file=j','file=used'),('id<as_u64(decl)','id<=as_u64(decl)'),
                ('return 3\n\tlet end=data.len','return 2\n\tlet end=data.len')],mode=='quick')
    if mode=='quick' and sys.argv[-1]=='sites': return
    rows = [r for r in rows if r[0]=='video']
    replay('video',video,video_tests(rows),len(rows),
           [('paused==2','paused==1'),(')!=8',')==8'),('==32','!=32'),('==128','!=128'),
            ('==512','!=512'),('if bundled','if not bundled'),('==2048','!=2048')],mode=='quick')
    if mode=='quick': return
    assert sum(batch['vectors'] for batch in evidence['rungs'][2].values())==len(vectors.read_text().splitlines())
    evidence['differential_passed']=True
    if mode=='differential': return
    report=task.result()
    evidence['passed']=all(case['exit']==0 for case in report.values())
    if hashlib.sha256(Path(laser).read_bytes()).hexdigest()!=evidence['binary_sha256']:
        evidence['passed']=False
        raise RuntimeError('compiler changed during check')
    if not evidence['passed']: raise SystemExit(1)


if __name__=='__main__':
    mode = sys.argv[1] if len(sys.argv)>1 else ''
    if mode not in ('build','quick','differential','bench','generate',''): raise SystemExit('unknown check mode')
    pool=ThreadPoolExecutor(max_workers=1)
    try:
        main(mode)
    finally:
        pool.shutdown()
        if not mode:
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
