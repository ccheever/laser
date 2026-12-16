"""Harvest from the pinned crate, compare stored answers and exercise K."""
from pathlib import Path
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys

here = Path(__file__).resolve().parent
src = here.parent
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'anatomy'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
commands = []
def run(*args, cwd=work, log=None, negative=False):
    args = list(map(str,args))
    commands.append(' '.join(args).replace(str(src),'.').replace(laser,'laser')
                    .replace(str(work),'$WORK').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'))
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if log:
        (work/log).write_text(p.stdout)
    if negative:
        if not p.returncode or 'FAIL test_cl_anatomy_' not in p.stdout:
            sys.exit('mutation failed to produce a mismatch\n'+p.stdout[-1000:])
    elif p.returncode:
        sys.exit(commands[-1]+'\n'+p.stdout[-2000:])
    return p.stdout

def literal(data):
    if isinstance(data,list):
        data = struct.pack('<'+'I'*len(data),*data)
    return 'b"' + ''.join('\\x%02x'%b for b in data) + '"'

def host_tests():
    return (here/'hosts_test.lsrk').read_text()+'\n'

def replay(raw):
    tests = ''.join((here/file).read_text() for file in
                    ['replay.lsrk','read_test.lsrk','provider_test.lsrk','written_test.lsrk','parameter_test.lsrk','ir_test.lsrk','policy_test.lsrk','location_test.lsrk','declarations_test.lsrk','literal_test.lsrk','rounds_test.lsrk','visits_test.lsrk','classes_test.lsrk','viewport_test.lsrk','view_test.lsrk','placement_test.lsrk'])
    tests+=host_tests()+(here/'membership_test.lsrk').read_text()
    bodies=[]
    for index,line in enumerate(raw.splitlines()):
        kind,*xs = line.split('\t')
        if kind=='hosts':
            fields='data payload text elements path want'.split()
            assert len(fields)==len(xs)
            args=[(name,literal(bytes(data) if name in ('text','want') else data))
                  for name,data in zip(fields,map(json.loads,xs))]
            body='cl_anatomy_test_hosts('+','.join(f'{k}: {v}' for k,v in args)+')'
        elif kind=='membership':
            fields='text ends packages exports names identities slots parts want rows'.split()
            assert len(fields)==len(xs)
            args=[(name,literal(bytes(data) if name in ('text','slots','parts','want') else data))
                  for name,data in zip(fields,map(json.loads,xs))]
            body='cl_anatomy_test_membership('+','.join(f'{k}: {v}' for k,v in args)+')'
        elif kind=='reach':
            rows,edges,name,want=map(json.loads,xs)
            body=f'cl_anatomy_test_reach(rows: {literal(rows)}, edges: {literal(edges)}, name: {name}, want: {literal(want)})'
        elif kind=='deny':
            row,v,reply,det,want=xs
            body=f'cl_anatomy_test_denied(row: {literal(row.encode())},v: {literal(v.encode())},reply: {reply},det: {det},want: {literal(json.loads(want).encode())})'
        elif kind=='snapshot':
            mask,want=xs
            body=f'cl_anatomy_test_snapshot(mask: {mask},want: {literal(bytes(json.loads(want)))})'
        elif kind=='rounds':
            packages,uses,provisions,injects,facts,want=map(json.loads,xs)
            body=(f'cl_anatomy_test_rounds(packages: {literal(packages)},uses: {literal(uses)},'
                  f'provisions: {literal(provisions)},injects: {literal(injects)},'
                  f'facts: {literal(facts)},want: {want})')
        elif kind=='literal':
            text,want=xs
            bindings=b''
            body=f'cl_anatomy_test_literal(text: {literal(text.encode())},bindings: {literal(bindings)},want: {want})'
        elif kind=='declarations':
            data,keys,parts,groups,marks,want=map(json.loads,xs)
            body=(f'cl_anatomy_test_declarations(text: {literal(bytes(data))},keys: {literal(keys)},'
                  f'parts: {literal(parts)},groups: {literal(groups)},marks: {literal(marks)},want: {literal(want)})')
        elif kind=='location':
            data,keys,value,now,prior,t,e,ot,oe,line,col=xs
            args=[('keys',keys),('now',now),('prior',prior),('tokens',t),
                  ('edges',e),('old_tokens',ot),('old_edges',oe)]
            body=(f'cl_anatomy_test_location(data: {literal(bytes(json.loads(data)))},value: {literal(value.encode())},'
                  +','.join(f'{name}: {literal(json.loads(x))}' for name,x in args)
                  +f',line: {line},col: {col})')
        elif kind=='policy':
            tag,mask,own,data,ids,app,flags,want=xs
            body=(f'cl_anatomy_test_policy(tag: {literal(tag.encode())},mask: {mask},own: {own},'
                  f'data: {literal(json.loads(data))},ids: {literal(bytes(json.loads(ids)))},'
                  f'app: {literal(bytes(json.loads(app)))},flags: {literal(bytes(json.loads(flags)))},'
                  f'want: {literal(json.loads(want))})')
        elif kind=='ir':
            source,rows,keys=xs
            body=(f'cl_anatomy_test_ir(s: {literal(source.encode())},'
                  f'stream: {literal(bytes(json.loads(rows)))},keys: {literal(bytes(json.loads(keys)))})')
        elif kind=='parameter':
            data,name,packages,exports,severity,message=xs
            body=(f'cl_anatomy_test_parameter(data: {literal(bytes(json.loads(data)))},name: {literal(name.encode())},'
                  f'packages: {literal(bytes(json.loads(packages)))},exports: {literal(bytes(json.loads(exports)))},'
                  f'kind: {severity},want: {literal(json.loads(message).encode())})')
        elif kind=='written':
            text,rows,quote,want=map(json.loads,xs)
            body=f'cl_anatomy_test_written(text: {literal(bytes(text))},data: {literal(rows)},quote: {quote},want: {literal(bytes(want))})'
        elif kind=='provider':
            pkg,edges,providers,want=map(json.loads,xs)
            body=f'cl_anatomy_test_provider(packages: {literal(pkg)},uses: {literal(edges)},provisions: {literal(providers)},want: {want})'
        elif kind in ('label','elements'):
            data,payload,key,want=map(json.loads,xs)
            body=(f'cl_anatomy_test_{kind}(data: {literal(data)},payload: {literal(payload)},'
                  f'key: {key},want: {literal(want)})')
        elif kind=='placement':
            data,payload,lines,comp,want,messages,status=map(json.loads,xs)
            body=(f'cl_anatomy_test_placement(data: {literal(data)},payload: {literal(payload)},'
                  f'lines: {literal(lines)},comp: {literal(bytes(comp))},want: {literal(want)},'
                  f'messages: {literal(bytes(messages))},status: {status})')
        elif kind=='uses':
            data,payload,key,want=map(json.loads,xs)
            body=(f'cl_anatomy_test_uses(data: {literal(data)},payload: {literal(payload)},'
                  f'key: {key},want: {want})')
        elif kind=='viewport':
            data,scope,held,returns,want=map(json.loads,xs)
            body=(f'cl_anatomy_test_viewport(data: {literal(data)},scope: {literal(scope)},'
                  f'held: {literal(held)},returns: {literal(returns)},want: {want})')
        elif kind=='classes':
            styles,selected,attrs,ids,want=map(json.loads,xs)
            body=(f'cl_anatomy_test_classes(styles: {literal(styles)},selected: {literal(selected)},'
                  f'attrs: {literal(attrs)},ids: {literal(bytes(ids))},want: {literal(want)})')
        elif kind=='visits':
            data,scope,want=map(json.loads,xs)
            body=f'cl_anatomy_test_visits(data: {literal(data)},scope: {literal(scope)},want: {literal(want)})'
        elif kind=='reads':
            nodes,scope,inside,want=map(json.loads,xs)
            body=f'cl_anatomy_test_reads(data: {literal(nodes)},scope: {literal(scope)},inside: {str(inside).lower()},want: {literal(want)})'
        elif kind=='style':
            i,g,k,native,normal,button=xs
            body=(f'cl_anatomy_groups_for({i})=={g} and cl_anatomy_library_knob({i})=={k}'
                  f' and cl_anatomy_control_rows(button: false,id: {i},native_row: {native})=={normal}'
                  f' and cl_anatomy_control_rows(button: true,id: {i},native_row: {native})=={button}')
        elif kind=='word':
            name,ok,group=xs
            key=literal(name.encode())
            body=f'cl_anatomy_word({key})=={ok} and cl_anatomy_group({key})=={group}'
        elif kind=='control':
            tag,ty,mask,role,bare,out=xs
            body=f'cl_anatomy_test_control(tag: {tag},kind: {ty},attrs: {mask},role: {role},bare: {bare},want: {literal(bytes(json.loads(out)))})'
        elif kind=='slot':
            data,error,want,flags=map(json.loads,xs)
            body=f'cl_anatomy_test_slot(data: {literal(data)},error: {str(error).lower()},want: {literal(want)},flags: {literal(flags)})'
        elif kind=='platform':
            facts,want=map(json.loads,xs)
            body=f'cl_anatomy_test_platform(data: {literal(facts)},want: {literal(want)})'
        else:
            raise ValueError(kind)
        bodies.append((kind,body))
    groups={}
    for kind,body in bodies: groups.setdefault(kind,[]).append(body)
    for kind,cases in groups.items():
        size=1 if kind=='reach' else 10
        for start in range(0,len(cases),size):
            tests+=f'\npub fn test_cl_anatomy_{kind}_{start}() -> bool:\n  facets no_gc, fuel\n'
            for body in cases[start:start+size]: tests+=f'  if not ({body}): return false\n'
            tests+='  return true\n'
    return tests

def harvest(bench):
    tree = Path(env['RUST_TREE']).resolve()
    cargo = run('cargo','build','--offline','--locked','--release','-p','contract-lower',
                '--message-format=json',cwd=tree,log='cargo.log')
    libs={}
    directories=set()
    for line in cargo.splitlines():
        if not line.startswith('{'): continue
        obj=json.loads(line)
        if obj['reason']!='compiler-artifact': continue
        directories.update(Path(f).parent for f in obj['filenames'])
        if obj['target']['name']=='serde_json' and obj['profile']['opt_level']=='0': continue
        for path in obj['filenames']:
            if path.endswith('.rlib'): libs[obj['target']['name']]=Path(path)
    from private import stage
    stage(tree,work,here)
    rust=['rustc','--edition=2024','-O','-Cpanic=abort','vectors.rs','-o','vectors']
    for name in ['contract_lower','exact_forma','contract_syntax','exact_kernel_style','serde_json','contract_types','contract_analyze','exact_num']:
        rust+=['--extern',name+'='+str(libs[name])]
    for base in sorted(directories):
        rust+=['-L','dependency='+str(base)]
    if bench:
        run('rustc','--edition=2024','--crate-name','bindings','--crate-type=rlib','abi/anatomy.rs','-Cpanic=abort','-O','-L','.','-l','static=anatomy')
        rust+=['--cfg','bench_run','--extern','bindings=libbindings.rlib','-L','.']
    run(*rust)
    if bench:
        print(run(sys.executable,'-c',"""import resource,subprocess,sys
p=subprocess.run(['./vectors'],capture_output=True,text=True,check=True)
print('workload,calls,rust_ns,k_ns')
print('\\n'.join(x for x in p.stdout.splitlines() if x.startswith('reach16,')))
print('combined_peak_rss_KiB',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=='darwin' else 1))"""))
        sys.exit(0)
    return run('./vectors',log='harvest.tsv')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    prod='\n'.join((src/f).read_text() for f in (src/'sources.txt').read_text().split())
    import assembly
    prod=assembly.stage(work,prod)
    (work/'anatomy.lsrk').write_text(prod)
    version=run(laser,'--version').strip()
    pin=re.search(r'git=([0-9a-f]{40})',version).group(1)
    if pin!=env['K_PIN']: sys.exit('compiler pin changed before build')
    native=run(laser,'build','anatomy.lsrk','--release','--lean','--static-lib','libanatomy.a','--emit-abi','abi',log='native.log')
    approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',native).groups())
    print('Lean',approved,total,flush=True)
    table=here/'vectors.tsv'
    if sys.argv[1:]==['replay']:
        raw=table.read_text()
    else:
        raw=harvest(sys.argv[1:]==['bench'])
        if sys.argv[1:]==['harvest']:
            sys.exit(0)
        if raw!=table.read_text(): sys.exit('Rust vectors changed. See harvest.tsv')
    tests=replay(raw)+''.join((here/f).read_text() for f in
                              ['misuse.lsrk','part_test.lsrk','component_test.lsrk'])
    names=re.findall(r'^pub fn (test_cl_anatomy_\w+)',tests,re.M)
    schema_tests=re.findall(r'^fn (test_sc_\w+)\(',prod,re.M)
    if set(schema_tests)!={'test_sc_unicode','test_sc_rows'}: sys.exit('schema tests changed')
    names+=schema_tests
    (work/'parity.lsrk').write_text(prod+tests)
    timeout=['--native-timeout-ms','3600000']
    result=json.loads(run(laser,'test','parity.lsrk',*timeout,'--json',log='parity.log'))
    entry,=result['entries']
    if not (result['ok'] and result['test_report_version']==2 and not result['entry_errors']
            and result['arms']==['native-o3','native-asan-ubsan','pilot']
            and entry['path']=='parity.lsrk' and entry['status']=='complete'
            and sorted(t['name'] for t in entry['tests'] if t['status']=='passed')==sorted(names)
            and result['passed']==len(names)>0): sys.exit('parity test mismatch')
    print(result['arms'],result['passed'],flush=True)
    if sys.argv[1:]==['replay']: return
    exported=re.sub(r'^fn test_sc_', '@export_abi\npub fn test_sc_',prod,flags=re.M)
    suite=exported+tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'suite.lsrk').write_text(suite)
    flags=[v for name in names for v in ('--wasm-export','laser_'+name)]
    run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32',*flags,log='wasm.log')
    print(run('node',here/'wasm.js',len(names)),flush=True)
    import faults
    (work/'fault.lsrk').write_text(faults.suite(prod,tests))
    refused=faults.rejected(run(laser,'test','fault.lsrk',*timeout,negative=True,log='fault.log'))
    print('rejected',refused,flush=True)
    evidence=dict(exact3=env['EXACT3_PIN'],compiler=pin,host=platform.platform(),
        rustc=run('rustc','--version').strip(),source_sha256=digest(prod.encode()),
        imports={name:digest((work/name).read_bytes()) for name in
                 ['views.lsrk','host_rows.lsrk','host_ops.lsrk','occurrences.lsrk','expansion.lsrk','classes.lsrk','table.lsrk','types.lsrk','component_names.lsrk','component_name_ops.lsrk','text.lsrk']},
        compiler_sha256=digest(Path(laser).read_bytes()),vectors_sha256=digest(raw.encode()),
        rung1=dict(approved=approved,residual=total-approved),rung2=dict(vectors=len(raw.splitlines()),
        passed=len(names),arms=result['arms'],wasm=len(names),included_schema_tests=schema_tests,refused=refused),commands=commands)
    if sys.argv[1:] in ([],['integrate']):
        import adapter
        evidence['adapter']=adapter.integrate(work,run,'abi/anatomy.rs','anatomy')
    (src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__': main()
