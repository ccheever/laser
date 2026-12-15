from pathlib import Path
import collections,csv,hashlib,json,os,re,sys,subprocess,tempfile
oracle=Path(__file__).resolve().parent
src=oracle.parent
sys.path.insert(0,str(src.parent/'oracle'))
from join import library,joined
from groups import sources
from replay import lit
from capture import prepare,tree,target,generate

def code():
    return library(syntax=True)+'\n'+'\n'.join(joined(f) for f in sources(src))

def tests(raw):
    cases=collections.defaultdict(list)
    for tag,*args in csv.reader(raw.splitlines(),delimiter='\t'):
        if tag in ('tag','attr','rename','html'):
            family=['tag','attr','rename','html'].index(tag)
            test=f'cl_tags_test_desc(family: {family}, name: {lit(args[0])}, expected: {lit(args[1])})'
        elif tag in ('list','wrap','flex','multicol'):
            mode=['list','wrap','flex','multicol'].index(tag)
            a,b=map(lit,args[:2])
            parent=args[2] if mode==1 else 'false'
            result=args[-2] if mode<2 else str(len(bytes.fromhex(args[-1])))
            test=f'cl_tags_test_validation(mode: {mode}, a: {a}, b: {b}, parent: {parent}, code: {result}, expected: {lit(args[-1])})'
        elif tag in ('host','link'):
            if tag=='host':
                data,nodes,want=args
                args=['','','',data,nodes,'false','0']
            else:
                want=''
            name,parent,attrs,data,nodes,terminal,code=args
            test=(f'cl_tags_test_tree(host: {str(tag=="host").lower()}, tag: {lit(name)}, parent: {lit(parent)}, '
                  f'attrs: {lit(attrs)}, data: {lit(data)}, raw: {lit(nodes)}, terminal: {terminal}, '
                  f'code: {code}, expected: {lit(want)})')
        elif tag=='head':
            test=f'cl_tags_test_head(index: {args[0]}, expected: {lit(args[1])})'
        elif tag=='prop':
            test=f'cl_tags_prop_ty({args[0]})=={args[1]}'
        elif tag in ('para','style'):
            fn='paragraph' if tag=='para' else 'style'
            test=f'cl_tags_{fn}({lit(args[0])})=={args[1]}'
        elif tag=='valued':
            k,kind,text,expected,rows=args
            test=f'cl_tags_test_valued(name: {lit(k)}, kind: {kind}, text: {lit(text)}, expected: {lit(expected)}, rows: {lit(rows)})'
        elif tag=='role':
            test=f'cl_tags_test_role(text: {lit(args[0])}, expected: {lit(args[1])})'
        elif tag=='spell':
            test=f'cl_tags_test_spell(mode: {args[0]}, name: {lit(args[1])}, expected: {lit(args[2])})'
        else:
            raise ValueError(tag)
        cases[tag].append('  if not ('+test+'): return false\n')
    return cases

def replay(cases):
    test=(oracle/'replay.lsrk').read_text()
    if 'host' in cases or 'link' in cases:
        test+=(oracle/'trees.lsrk').read_text()
    for tag,group in cases.items():
        size=4 if tag in ('spell','role') else 16
        for i in range(0,len(group),size):
            test+=f'\npub fn test_cl_tags_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            test+=''.join(group[i:i+size])+'  return true\n'
    return test

def run(*args,log='command',success=True):
    p=subprocess.run(args,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(log+'.log')).write_text(p.stdout)
    if success and p.returncode:
        print(p.stdout[:1800])
        sys.exit(f'{log} failed ({p.returncode})')
    return p

if __name__=='__main__':
    laser=os.environ['LASER']
    work=Path(tempfile.mkdtemp(prefix='lower-tags.',dir=target))
    os.environ['TMPDIR']=str(work)
    print(work,flush=True)
    committed=(oracle/'vectors.tsv').read_text()
    if sys.argv[1:]==['mutant']:
        (work/'test.lsrk').write_text(code()+replay(tests(committed)))
        sys.exit(run(laser,'test','test.lsrk',success=False).returncode)
    bench=sys.argv[1:]==['bench']
    if sys.argv[1:] and not bench:
        sys.exit('usage: ./check.sh [bench]')
    cmd=['cargo','build','--offline','--locked','--release','-p','contract-lower','-p','contract-syntax','-p','exact-kernel-style']
    subprocess.run(cmd,cwd=tree,check=True)
    raw=prepare(work)
    assert raw==committed,'Rust vectors changed'
    cases=tests(raw)
    source=code()
    prefix=library(syntax=True)
    assert source.startswith(prefix)
    body=source[len(prefix):]
    (work/'catalog.lsrk').write_text(source)
    (work/'test.lsrk').write_text(source+replay(cases))
    verify=run(laser,'verify','catalog.lsrk','--lean',log='lean').stdout
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    run(laser,'build','catalog.lsrk','--release','--lean','--static-lib','libcatalog.a','--emit-abi','abi',log='native')
    if bench:
        os.environ['K_ABI']=str(work/'abi')
        (work/'bench.rs').write_bytes((oracle/'bench.rs').read_bytes())
        paths=[target/'release/deps',*sorted(target.glob('release/build/*/*/out'))]
        deps=[arg for d in paths for arg in ('-L',f'dependency={d}')]
        run('rustc','--edition=2024','-O','-C','panic=abort','bench.rs',*deps,
            '--extern',f'contract_lower={target}/release/libcontract_lower.rlib',
            '-L',work,'-l','static=catalog',log='bench_build')
        print(run('/usr/bin/time','-f','peak_rss_kib=%M','./bench',log='bench').stdout)
        sys.exit(0)
    generated=generate(work)
    result=run(laser,'test','test.lsrk',log='tests')
    print(result.stdout,flush=True)
    passed,count=map(int,re.search(r'(\d+)/(\d+) passed',result.stdout).groups())
    assert passed==count and count>0 and '3-arm parity' in result.stdout
    suite=(work/'test.lsrk').read_text().replace('pub fn test_cl_tags_', '@export_abi\npub fn test_cl_tags_')
    (work/'suite.lsrk').write_text(suite)
    names=re.findall(r'^pub fn (test_cl_tags_\w+)\(',suite,re.M)
    assert len(names)==count
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
        *[arg for name in names for arg in ('--wasm-export','laser_'+name)],log='wasm')
    print(run('node',oracle/'wasm.js',str(count),log='wasm_tests').stdout,flush=True)
    from mutations import seeds
    for i,(tag,before,after) in enumerate(seeds):
        assert body.count(before)==1,before
        (work/'mutant.lsrk').write_text(prefix+body.replace(before,after)+replay({tag:cases[tag]}))
        result=run(laser,'test','mutant.lsrk',success=False,log='mutation'+str(i))
        if not result.returncode or 'FAIL test_cl_tags_' not in result.stdout:
            sys.exit(f'mutation {i} {before!r} not refused by replay: {result.stdout[:600]}')
    print(len(seeds),'mutations refused',flush=True)
    import platform,shutil
    def pin(file,key):
        if 'KPORT' in os.environ:
            return (Path(os.environ['KPORT'])/file).read_text().strip()
        return os.environ[key]
    evidence=dict(pins=dict(laser=pin('compiler-pin','K_PIN'),exact3=pin('exact3-pin','EXACT3_PIN')),
                  rust=run('rustc','--version').stdout.strip(),host=platform.platform(),
                  compiler_sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),
                  source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                  vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
                  rung1=dict(commands=['laser verify catalog.lsrk --lean',
                    'laser build catalog.lsrk --release --lean --static-lib libcatalog.a',
                    'laser build suite.lsrk --target=wasm32 --release --lean --wasm-export laser_test_cl_tags_* (each test)'],
                    approved=approved,residual=total-approved),
                  rung2=dict(commands=[' '.join(cmd),'rustc -O capture.rs (see capture.py)','./capture','rustc --cfg tag_generate -O capture.rs (see capture.py)','./generate',
                    'laser test test.lsrk','node oracle/wasm.js '+str(count),'laser test mutant.lsrk','./generate <entry> for each instrumented binding'],
                    tests=passed,wasm_tests=count,generated=generated,mutations_refused=len(seeds),
                    vectors={tag:len(v) for tag,v in cases.items()}))
    (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
