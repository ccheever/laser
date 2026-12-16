from pathlib import Path
import collections, hashlib, json, os, re, shlex, shutil, struct, subprocess, sys
import overlay

root = Path.cwd()
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cp_tabs'
work.mkdir(parents=True, exist_ok=True)
os.environ['TMPDIR'] = str(work)
laser = Path(os.environ['LASER']).resolve()
sys.path.append(str(Path(os.environ.get('CP_TABS_PARENT',root.parent))/'oracle'))
from pins import pins
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
evidence = dict(rungs={'1':[], '2':[], '3':[]})

def command(args):
    return shlex.join(list(map(str,args))).replace(str(laser),'$LASER').replace(str(root),'$PORT')

def run(rung, *args, **fields):
    p = subprocess.run(args, cwd=work, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    row = dict(command=command(args), exit=p.returncode, **fields)
    evidence['rungs'][str(rung)].append(row)
    m = re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)', p.stdout)
    if not m: m=re.search(r'LEAN (\d+)/(\d+)',p.stdout)
    if not m:
        m=re.search(r'(\d+)/(\d+) Lean-certified',p.stdout)
    if m:
        row.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    print(row, flush=True)
    if p.returncode:
        row['output']=p.stdout[-2000:].replace(str(work),'$BUILD')
        print(row['output'])
        p.check_returncode()
    return p.stdout

from source import source

def collect():
    if mode=='seed':
        from seed import seed
        trace=seed(rust,work,run)
        log=None
        cmd=['./seed','--test-threads=1']
    else:
        cmd, trace, log = overlay.capture(rust,work)
    calls = collections.Counter()
    vectors = collections.defaultdict(dict)
    for line in trace.read_text().splitlines():
        case, op, data, answer = json.loads(line)
        key = tuple(data)
        assert vectors[op].setdefault(key, answer) == answer
        calls[(case,op)]+=1
    cases = sorted(re.findall(r'^test (tabs::tests::\w+) \.\.\. ok',log.read_text(),re.M)) if log else ['boot_tablist','seeded_trees']
    assert cases
    corpus = {'tests':cases, 'calls':[[*k,n] for k,n in sorted(calls.items())]}
    for op, table in vectors.items():
        corpus[op] = [[k,v] for k,v in sorted(table.items())]
    path = work/'seed.json' if mode=='seed' else Path('oracle/vectors.json')
    data = json.dumps(corpus,separators=(',',':'))+'\n'
    if mode in ('seed','harvest'): path.write_text(data)
    assert path.read_text()==data, 'Rust observations differ from committed vectors'
    evidence['rungs']['2'].append(dict(command=command(cmd), exit=0, tests=len(cases),
        events=sum(calls.values()), vectors={k:len(v) for k,v in vectors.items()},
        digest=hashlib.sha256(data.encode()).hexdigest()))

def literal(words):
    return 'b"'+''.join('\\x%02x'%b for w in words for b in struct.pack('<I',w))+'"'

def tests(only=None):
    corpus = json.loads((work/'seed.json' if mode=='seed' else Path('oracle/vectors.json')).read_text())
    result = Path('oracle/state.lsrk').read_text()
    for op in sorted(corpus.keys()-{'calls','tests'}):
        if only and only!=op: continue
        outputs=max(1,max(len(answer) for _,answer in corpus[op]))
        maximum=max(8,max(len(data) for data,_ in corpus[op]))
        result+='\n'+Path('oracle/'+op+'.lsrk').read_text().replace('INPUT_WORDS',str(maximum)).replace('OUTPUT_WORDS',str(outputs))
        for i,(data,answer) in enumerate(corpus[op]):
            if i%20==0:
                if i: result+='\treturn 0\n'
                result+=f'\n@export_abi\npub fn test_cp_tabs_{op}_{i}() -> u32:\n\tfacets fuel\n'
            result+=f'\tif not cp_tabs_check_{op}(input: {literal(data)}, expected: {literal(answer)}): return {i+1}\n'
        result+='\treturn 0\n'
    return result

def suite(s):
    (work/'suite.lsrk').write_text(s)
    count=s.count('pub fn test_cp_tabs_')
    result=json.loads(run(2,laser,'test','suite.lsrk','--pilot-fuel','200000000','--json'))
    assert result['ok'] and result['passed']==count>0 and len(result['entries'])==1
    assert result['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1].update(passed=count, arms=['optimized','sanitizers','Pilot'])
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32',
        '--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm')
    assert int(run(2,'node',root/'oracle/wasm.js',passed=count))==count

def main():
    evidence.update(pins(rust,laser))
    assert 'git='+evidence['compiler'] in subprocess.check_output([laser,'--version'],text=True)
    if mode=='sweep':
        from sweep import sweep
        return sweep(root,work,laser)
    s = source(work)
    (work/'tabs.lsrk').write_text(s)
    run(1,laser,'build','tabs.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libtabs.a')
    cert=(work/'abi/tabs.rs').read_text()
    m=re.search(r'(\d+)/(\d+) (?:Lean-certified|CheckIr sites approved)',cert)
    assert m,cert[:300]
    evidence['rungs']['1'][-1].update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if mode=='integration':
        import integration
        return integration.integration(rust,work,evidence['rungs']['3'])
    if mode=='bench':
        from bench import bench
        return bench(rust,work,run,pins(rust,laser))
    if mode not in ('dev','bench'): collect()
    replay = tests()
    suite(s+replay)
    if mode not in ('dev','seed'):
        import bypass,mutations
        bypass.bypass(work,evidence['rungs']['2'])
        bypass.direct(rust,work,run,evidence['rungs']['2'])
        mutations.verify(work,laser,s,tests,evidence['rungs']['2'])

        from sweep import audit
        audit(evidence['rungs']['2'])
        if mode=='all':
            from integration import integration
            integration(rust,work,evidence['rungs']['3'])

if __name__=='__main__':
    try: main()
    finally:
        if mode=='integration':
            (work/'integrated.json').write_text(json.dumps(evidence,indent=2)+'\n')
        if mode in ('dev','all','harvest','replay'):
            (work/(mode+'.json') if mode in ('dev','replay') else Path('evidence.json')).write_text(json.dumps(evidence,indent=2)+'\n')
