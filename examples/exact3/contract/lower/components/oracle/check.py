import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from stage import root, work, tree, stage
group=root.parent
parent=Path(os.environ.get('CL_PARENT',group.parent))
sys.path.insert(0,str(parent/'oracle'))
import join
env=os.environ
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
laser=env['LASER']
cargo=['cargo','test','--offline','--locked','-p','contract-lower']
def run(args,label,cwd=work,negative=False):
    print(label,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(label+'.log')).write_text(p.stdout)
    if bool(p.returncode)!=negative:
        print(p.stdout[-2300:])
        raise SystemExit(label+' unexpected status '+str(p.returncode))
    return p.stdout

def digest(data):
    return hashlib.sha256(data).hexdigest()

def harvest():
    run([sys.executable,'-B',root/'stage.py'],'stage')
    env['CL_VECTORS']=str(work/'answers')
    env['CL_SHARE']=str(work/'share.tsv')
    env['CL_PROJECT']=str(work/'project.tsv')
    (work/'project.tsv').unlink(missing_ok=True)
    (work/'share.tsv').unlink(missing_ok=True)
    (work/'answers').unlink(missing_ok=True)
    out=run(cargo+['--lib','components_oracle'],'harvest',work/'reference')
    assert 'components_oracle ... ok' in out
    return (work/'answers').read_bytes()+(work/'share.tsv').read_bytes()+(work/'project.tsv').read_bytes()

def lit(s):
    return 'b"'+''.join('\\x%02x'%c for c in s.encode())+'"'

def words(s):
    data=b''.join(int(n).to_bytes(4,'little') for n in s.split(',') if n)
    return 'b"'+''.join('\\x%02x'%c for c in data)+'"'

def tests(raw):
    checks=collections.defaultdict(list)
    for line in raw.decode().splitlines():
        tag,*row=line.split('\t')
        if tag=='name':
            key,base,want=row
            check=f'cl_components_test_name(base: {lit(base)}, key: {key}, want: {lit(want)})'
        elif tag in ('counts','prune'):
            a,b,want=map(words,row)
            check=f'cl_components_test_graph(prune: {str(tag=="prune").lower()}, a: {a}, b: {b}, want: {want})'
        elif tag=='literal':
            a,b,c,d=row
            check=f'(cl_components_literal(mode: {a}, flags: {b}, family: {c})=={d})'
        elif tag=='key':
            a,b,c,d=row
            check=f'cl_components_test_key(code: {a}, line: {b}, col: {c}, want: {lit(d)})'
        elif tag=='call':
            a,b,c,d,e,f=row
            check=f'cl_components_test_call(a: {words(a)}, b: {words(b)}, props: {c}, args: {d}, framed: {e}, frame: {f})'
        elif tag=='context':
            t,a,b,w=row
            check=f'cl_components_test_context(text: {lit(t)}, a: {words(a)}, b: {words(b)}, want: {words(w)})'
        elif tag=='derive':
            a,b,c,d,w=map(words,row)
            check=f'cl_components_test_derive(a: {a}, b: {b}, c: {c}, d: {d}, want: {w})'
        elif tag=='style':
            vals=', '.join(k+': '+words(v) for k,v in zip('abcde',row[:5]))
            check=f'cl_components_test_style({vals}, numeric: {str(row[5]=="1").lower()})'
        elif tag=='view':
            t,d,c,p,f=row
            check=f'cl_components_test_view(text: {lit(t)}, data: {words(d)}, classes: {str(c=="1").lower()}, display: {p}, framed: {f})'
        elif tag=='instances':
            a,b,w=map(words,row)
            check=f'cl_components_test_instances(a: {a}, b: {b}, want: {w})'
        elif tag=='base':
            a,b=row
            check=f'(cl_components_base({lit(a)})=={b})'
        elif tag=='reads':
            e,r,o,y=row
            check=f'cl_components_test_reads(data: {words(e)}, reader: {r},owner: {o},want: {y})'
        elif tag=='buckets':
            d,w,m=row
            check=f'cl_components_test_buckets(data: {words(d)}, want: {words(w)}, maximum: {m})'
        elif tag=='admit':
            a,b,c,n,r,k,m=row
            check=f'cl_components_test_admit(a: {words(a)}, b: {words(b)}, c: {words(c)}, nodes: {n}, reps: {r}, want: {words(k)}, work: {words(m)})'
        elif tag in ('design','work'):
            continue
        else: raise ValueError(tag)
        checks[tag].append(f'  if not {check}: return false\n')
    text=(root/'replay.lsrk').read_text()
    text+='\n'+(root/'arrays.lsrk').read_text()
    if 'derive' in checks: text+='\n'+(root/'derive.lsrk').read_text()
    if 'context' in checks: text+='\n'+(root/'context.lsrk').read_text()
    if 'call' in checks: text+='\n'+(root/'calls.lsrk').read_text()
    if 'key' in checks: text+='\n'+(root/'regions.lsrk').read_text()
    if 'literal' in checks: text+='\n'+(root/'policy.lsrk').read_text()
    if 'style' in checks: text+='\n'+(root/'style.lsrk').read_text()
    if 'view' in checks: text+='\n'+(root/'view.lsrk').read_text()
    if 'instances' in checks: text+='\n'+(root/'project.lsrk').read_text()
    if 'reads' in checks: text+='\n'+(root/'sharing.lsrk').read_text()
    if 'name' in checks and 'admit' in checks:
        for name in ('catalog','directory','preparation','registry','vertices','visits','thunks','subjects','class_rows','providers','documents','checked_types','scope_reads','families','design_cache','plan_rows','svg_calls','publication_calls','file_names','shape_runs','equality_calls','component_scope'):
            part=(root/(name+'.lsrk')).read_text()
            if name=='documents':
                from seams import document_fixture
                part=part.replace('// FILE_FIXTURE',document_fixture(parent))
            text+='\n'+part
    for tag,lines in checks.items():
        for i in range(0,len(lines),8):
            text+=f'\npub fn test_cl_components_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            text+=''.join(lines[i:i+8])+'  return true\n'
    return text,{k:len(v) for k,v in checks.items()}

def lean(log):
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    return dict(approved=a,residual=t-a)

def main(mode):
    compiler=digest(Path(shutil.which(laser)).read_bytes())
    body='\n'.join(join.joined(group/f) for f in (group/'sources.txt').read_text().split())
    from folds import dependency
    from seams import imports,providers,additions
    paths=[group/f for f in (group/'sources.txt').read_text().split()]
    active=dependency(parent,join)+'\n'+providers(parent,paths)+body
    source=imports(parent,work,paths)+join.import_records(active+'\n'+additions(parent,paths,active))
    shutil.copyfile(parent/'types.lsrk',work/'types.lsrk')
    (work/'components.lsrk').write_text(source)
    native=['build','components.lsrk','--release','--lean','--static-lib','libcomponents.a','--emit-abi','abi']
    if mode not in ('record','replay','faults'):
        proof=lean(run([laser,*native],'build'))
    if mode=='build': return
    if mode=='faults':
        from mutate import verify
        print(verify(run,laser,work,source,tests((root/'vectors.tsv').read_bytes())[0]))
        return
    if mode=='integrate':
        from adapter import integrate
        print(integrate(work,run,stage))
        return
    if mode=='bench':
        original=(tree/'contract/lower/src/components.rs').read_text()
        (work/'original.rs').write_text(original[original.index('pub(crate) struct ContextKey'):original.index('#[derive(Debug, Clone)]')])
        shutil.copyfile(root/'bench.rs',work/'bench.rs')
        run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=components'],'bench_build')
        print(run(['./bench'],'samples'))
        return
    if mode=='record':
        (root/'vectors.tsv').write_bytes(harvest())
        return
    raw=(root/'vectors.tsv').read_bytes()
    if mode=='full':
        assert harvest()==raw,'oracle changed'
    suite,counts=tests(raw)
    (work/'suite.lsrk').write_text(source+'\n'+suite)
    log=run([laser,'test','suite.lsrk'],'parity')
    n,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert n==total and n and '3-arm parity' in log
    print(log[-250:],counts,flush=True)
    if mode=='replay': return
    exports=re.findall(r'pub fn (test_cl_components_\w+)',suite)
    assert len(exports)==n
    (work/'wasm.lsrk').write_text(source+'\n'+suite.replace('pub fn test_', '@export_abi\npub fn test_'))
    wasm=['build','wasm.lsrk','--release','--lean','--target=wasm32']
    wp=lean(run([laser,*wasm,*[x for f in exports for x in ['--wasm-export','laser_'+f]]],'wasm'))
    run(['node',root/'wasm.js',str(n)],'node')
    from mutate import verify
    mutations=verify(run,laser,work,source,suite)
    assert compiler==digest(Path(shutil.which(laser)).read_bytes())
    if mode=='k': return
    version=run([laser,'--version'],'version').strip()
    assert 'git='+env['K_PIN'] in version
    from adapter import integrate
    integration=integrate(work,run,stage)
    assert compiler==digest(Path(shutil.which(laser)).read_bytes())
    ev=dict(rung3=integration,compiler_version=version,pins=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN']),
        compiler_sha256=compiler,host=platform.platform(),rust=run(['rustc','--version'],'rust',tree).strip(),
        joined_sha256=digest(source.encode()),
        modules={p:digest((work/p).read_bytes()) for p in ('occurrences.lsrk','classes.lsrk','expansion.lsrk','table.lsrk','types.lsrk')},vectors_sha256=digest(raw),
        rung1=dict(commands=['laser '+' '.join(native),'laser '+' '.join(wasm)+' --wasm-export laser_test_cl_components_*'],native=proof,wasm=wp),
        rung2=dict(commands=[' '.join(cargo)+' --lib components_oracle','laser test suite.lsrk','node oracle/wasm.js '+str(n),'laser test mutant.lsrk'],passed=n,wasm=n,cases=counts,mutations_refused=len(mutations),refused=mutations))
    from ledger import rows
    # Snapshot pins describe recorded mutation runs independently of the
    # compiler executing the current replay.
    broad={}
    for file in (group/'sources.txt').read_text().split():
        table=root/'mutations'/Path(file).with_suffix('.tsv')
        results=collections.Counter(r['result'] for r in rows(table))
        pin='335a4d4504eec71fe52b2eec6c4cfcbad0c7b039'
        latest='3214567e49a7c269f30b969994aa3e2fde1541a2'
        if file in ('thunks.lsrk','visits.lsrk'): pin=[pin,latest]
        if file in ('design_cache.lsrk','plan_rows.lsrk','svg_calls.lsrk','publication_calls.lsrk','file_names.lsrk','shape_runs.lsrk','equality_calls.lsrk','component_scope.lsrk','subjects.lsrk','class_rows.lsrk','providers.lsrk','scope_reads.lsrk','families.lsrk','documents.lsrk','checked_types.lsrk'): pin=latest
        broad[file]=dict(pin=pin,
            source_sha256=digest((group/file).read_bytes()),table_sha256=digest(table.read_bytes()),
            tried=sum(results.values()),refused=results['refused'],equivalent=results['SURVIVED'])
    ev['rung2']['sweeps']=broad
    (group/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
if __name__=='__main__': main(sys.argv[1] if len(sys.argv)>1 else 'full')
