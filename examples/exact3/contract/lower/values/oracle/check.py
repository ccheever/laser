"""Scratch-only private test overlay and differential replay."""
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
here = Path(__file__).resolve().parent
src = here.parent
root = src.parent
sys.path.insert(0, str(root/'oracle'))
from join import joined, library, import_records
from groups import sources, vendor_deps
sys.path.insert(0,str(here/"adapter"))
from integrate import integrate, counts
from mutate import focus
from generate import generated as generate_cases
from faults import inputs, mutations
from concurrent.futures import ThreadPoolExecutor

env = os.environ
tree = Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
work = Path(env['CARGO_TARGET_DIR']).resolve()/'lower_values'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
overlay = work/'reference'
lower = overlay/'contract/lower/src'
laser = env['LASER']
commands = collections.defaultdict(list)
def run(name, *args, cwd=work, rung=2, refuse=False):
    print(name, flush=True)
    child=dict(env)
    if sys.platform=='darwin' and args[:2]==(laser,'test'):
        child['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    p = subprocess.run(args, cwd=cwd, env=child, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_text(p.stdout)
    commands[rung].append(' '.join(str(a).replace(str(work), '$WORK').replace(laser, 'laser')
                                   .replace(str(src), '.') for a in args))
    if p.returncode != (1 if refuse else 0):
        print(p.stdout[-3000:])
        sys.exit(f'{name} exited {p.returncode}')
    return p.stdout

def prepare():
    if tree is None: sys.exit('Set RUST_TREE to the pinned workspace for the Rust comparison')
    shutil.rmtree(overlay,ignore_errors=True)
    shutil.copytree(tree, overlay, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    (work/'answers.tsv').unlink(missing_ok=True)
    with (lower/'values.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod values_capture;\n')
    capture=(here/'capture.rs').read_text()+'\n'+(here/'syntax.rs').read_text()
    capture+='\nmod arm_projection {\n'+(here/'adapter/arms.rs').read_text()+'\n}\n'+(here/'arm_capture.rs').read_text()
    capture+='\nmod stream {\n'+(here/'adapter/stream.rs').read_text()+'\n}\n'+(here/'overflow_cases.rs').read_text()
    capture+='\n'+(here/'height_cases.rs').read_text()+'\n'+(here/'position_cases.rs').read_text()
    capture+='\n'+(here/'edit_cases.rs').read_text()
    capture+='\n'+(here/'box_cases.rs').read_text()
    capture+='\n'+(here/'flex_cases.rs').read_text()
    capture+='\n'+(here/'admission_cases.rs').read_text()
    capture+='\n'+(here/'fields_cases.rs').read_text()
    capture+='\n'+(here/'describe_cases.rs').read_text()
    capture+='\n'+(here/'guard_cases.rs').read_text()
    capture+='\n'+(here/'extra.rs').read_text()
    overflow=lower/'overflow.rs'
    overflow.write_text(overflow.read_text().replace('Overflow<\'a>(Vec<Case','Overflow<\'a>(pub(crate) Vec<Case'))
    shutil.copy(lower/'values/tests.rs',lower/'values/original_cases.rs')
    with (lower/'values/tests.rs').open('a') as f:
        f.write('\npub(super) fn observed_visits(v:Option<usize>)->Option<usize>{STRING_ARM_VISITS.with(|c|c.replace(v))}\n')
    (lower/'values/values_capture.rs').write_text(capture)
    env['CL_VALUES_VECTORS'] = str(work/'answers.tsv')
    run('harvest', 'cargo','test','--offline','--locked','-p','contract-lower','--lib',
        'values::values_capture::','--','--test-threads=1', cwd=overlay)
    observed=counts((work/'harvest.log').read_text())
    assert observed['passed']==capture.count('#[test]')+(lower/'values/original_cases.rs').read_text().count('#[test]'),observed
    raw=(work/'answers.tsv').read_text()
    assert raw.count('arms\t')>0
    return raw

def lit(raw):
    if raw=="-": return 'b""'
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(raw))+'"'

def tests(raw):
    groups = collections.defaultdict(list)
    for row in raw.splitlines():
        family, *a = row.split('\t')
        if family=='style':
            expr=f'cl_values_style_syntax(target: 0, rows: {lit(a[0])})=={a[1]} and cl_values_four_sided({lit(a[0])})=={a[2]}'
        elif family=='height':
            expr=f'cl_values_test_height(visible: {a[0]}, kind: {a[1]}, raw: {lit(a[2])}, bits: {a[3]}, px: {a[4]}, other: {a[5]}, tag: {a[6]}, expected: {lit(a[7])})'
        elif family=='role':
            expr=f'cl_values_test_role(name: {lit(a[0])}, text: {lit(a[1])}, colour: {a[2]}, lead: {lit(a[3])}, clause: {lit(a[4])}, shifted: {lit(a[5])})'
        elif family=='edit':
            expr=f'cl_values_test_edit(name: {lit(a[0])}, text: {lit(a[1])}, error: {a[2]}, folds: {lit(a[3])}, probes: {lit(a[4])}, expected: {lit(a[5])})'
        elif family=='box':
            expr=f'cl_values_test_box(tag: {lit(a[0])}, inside: {a[1]}, svg: {a[2]}, text: {lit(a[3])}, raw: {lit(a[4])}, mask: {lit(a[5])}, code: {a[6]}, expected: {lit(a[7])})'
        elif family=='flex':
            expr=f'cl_values_test_flex(text: {lit(a[0])}, grow: {a[1]}, shrink: {a[2]}, expected: {lit(a[3])}, valid: {a[4]}, bounds: {a[5]}, basis: {a[6]})'
        elif family=='number':
            expr=f'cl_values_test_number(bits: {a[0]}, whole: {a[1]}, width: {lit(a[2])}, msg: {lit(a[3])}, neg: {a[4]})'
        elif family=='glass':
            expr=f'cl_values_test_glass(text: {lit(a[0])}, bits: {a[1]}, msg: {lit(a[2])})'
        elif family=='admit':
            expr=f'cl_values_test_admit(prop: {a[0]}, kind: {a[1]}, text: {lit(a[2])}, bits: {a[3]}, ty: {a[4]}, label: {lit(a[5])}, code: {a[6]}, expected: {lit(a[7])})'
        elif family=='material':
            expr=f'cl_values_test_material(text: {lit(a[0])}, expected: {lit(a[1])})'
        elif family=='field':
            expr=f'cl_values_test_field(dirs: {a[0]}, tag: {lit(a[1])}, text: {lit(a[2])}, raw: {lit(a[3])}, index: {a[4]}, expected: {lit(a[5])})'
        elif family=='scheme':
            expr=f'cl_values_scheme_colours(b"\\x{int(a[0]):02x}")=={a[1]}'
        elif family=='pair':
            expr=f'cl_values_test_pair(member: {lit(a[0])}, op: {a[1]}, rhs: {lit(a[2])}, literal: {a[3]}, expected: {lit(a[4])})'
        elif family=='grid':
            expr=f'cl_values_test_grid(text: {lit(a[0])}, replies: {lit(a[1])}, changed: {a[2]}, expected: {lit(a[3])})'
        elif family=='describe':
            expr=f'cl_values_test_describe(code: {a[0]}, row: {a[1]}, reason: {lit(a[2])}, expected: {lit(a[3])})'
        elif family=='guard':
            expr=f'cl_values_test_guard(name: {lit(a[0])}, row: {a[1]}, kind: {a[2]}, text: {lit(a[3])}, bits: {a[4]}, code: {a[5]}, reason: {lit(a[6])}, expected: {lit(a[7])})'
        elif family=='abs':
            expr=f'cl_values_contains_absolute(name: {lit(a[0])}, value: {lit(a[1])}, literal: true)=={a[2]}'
        elif family=='position':
            expr=f'cl_values_test_position(node: {a[0]}, fixed: {lit(a[1])}, text: {lit(a[2])}, raw: {lit(a[3])}, bits: {a[4]}, code: {a[5]}, expected: {lit(a[6])})'
        elif family=='overflow':
            expr=f'cl_values_test_overflow(text: {lit(a[0])}, end: {a[1]}, raw: {lit(a[2])}, flags: {a[3]}, expected: {lit(a[4])})'
        elif family=='arms':
            expr=f'cl_values_test_arms(raw: {lit(a[0])}, spans: {lit(a[1])}, target: {lit(a[2])}, visits: {a[3]})'
        elif family=='prop':
            expr=f'cl_values_test_prop(prop: {a[0]}, name: {lit(a[1])}, tag: {a[2]}, expected: {lit(a[3])})'
        elif family=='metric':
            expr=f'cl_values_test_metric(text: {lit(a[0])}, written: {a[1]}, named: {a[2]}, expected: {lit(a[3])})'
        elif family=='grouped':
            expr=f'cl_values_test_grouped(name: {lit(a[0])}, expected: {lit(a[1])})'
        elif family=='target':
            expr = f'cl_values_target_literal({lit(a[0])})=={a[1]}'
        else:
            raise ValueError(family)
        groups[family].append('  if not ('+expr+'): return false\n')
    return groups

def replay(groups):
    body = (here/'replay.lsrk').read_text()+(here/'arm_replay.lsrk').read_text()
    body+=(here/'overflow_replay.lsrk').read_text()
    body+=(here/'position_replay.lsrk').read_text()
    if 'height' in groups: body+=(here/'height_replay.lsrk').read_text()
    body+=(here/'edit_replay.lsrk').read_text()
    body+=(here/'box_replay.lsrk').read_text()
    body+=(here/'flex_replay.lsrk').read_text()
    body+=(here/'admission_replay.lsrk').read_text()
    body+=(here/'fields_replay.lsrk').read_text()
    body+=(here/'describe_replay.lsrk').read_text()
    body+=(here/'guard_replay.lsrk').read_text()
    body+=(here/'limits.lsrk').read_text()
    for family, checks in groups.items():
        for i in range(0,len(checks),12):
            body+=f'\npub fn test_cl_values_{family}_{i}() -> bool:\n  facets no_gc, fuel\n'
            body+=''.join(checks[i:i+12])+'  return true\n'
    return body

def audit_used_base():
    # Check the entire shared base directory, including modules outside the join.
    snapshots=root.parents[1]/'base/snapshot'
    latest=max(d for d in snapshots.iterdir() if d.is_dir() and d.name.isdigit())
    matches={}
    vendor=root/'vendor/base'
    for path in sorted(vendor.rglob('*.lsrk')):
        file=path.relative_to(vendor).as_posix()
        data=path.read_bytes()
        assert data==(latest/file).read_bytes(), 'base snapshot drift: '+file
        matches[file]=latest.name
        print('base',file,latest.name,flush=True)
    assert {'fields.lsrk','text.lsrk','checksum.lsrk','radix.lsrk','cursor.lsrk','number.lsrk'}<=matches.keys()
    return matches

def program():
    deps=[root/'vendor'/(key+'.lsrk') for key in vendor_deps['styles'] if key.startswith(('kernel/', 'num/'))]
    deps+=sources(root/'tags')+[root/'locales'/(n+'.lsrk') for n in ['intersect','projection','media']]
    prefix=library(syntax=True)+'\n'+'\n'.join(joined(p).expandtabs(2) for p in deps)
    # These producer declarations are already in the lead's params group.
    for path,func in [('params','cl_params_after'),
        ('var_tokens','cl_params_edge'),
        ('var_tokens','cl_var_tokens_host_property')]:
        raw=joined(root/'params'/(path+'.lsrk'))
        prefix+='\n'+re.search(r'^(?:pub )?fn '+func+r'\([^\n]+\n(?:  [^\n]*\n)+',raw,re.M)[0]
    body = '\n'.join(joined(p) for p in sources(src))
    if not (work/'types.lsrk').exists() or (work/'types.lsrk').read_bytes()!=(root/'types.lsrk').read_bytes():
        shutil.copy(root/'types.lsrk',work)
    return import_records(prefix+'\n'+body)+'\n'

def sha(data):
    return hashlib.sha256(data).hexdigest()

if __name__=='__main__':
    os.chdir(work)
    compiler=Path(shutil.which(laser))
    compiler_hash=sha(compiler.read_bytes())
    vectors = here/'vectors.tsv'
    mode=sys.argv[1:]
    if mode not in ([], ['bench'], ['capture'], ['k-only']):
        sys.exit('usage: check.sh [k-only|bench|capture]')
    bench=mode==['bench']
    standalone=mode==['k-only']
    if not standalone:
        raw=prepare()
        if mode==['capture']:
            print(work/'answers.tsv',work/'answers.tsv.bindings')
            sys.exit()
        assert (work/'answers.tsv.bindings').read_bytes()==(here/'bindings.txt').read_bytes()
        assert raw==vectors.read_text(), 'Rust vectors drifted'
    else:
        raw=vectors.read_text()
    base=audit_used_base()
    groups=tests(raw)
    code=program()
    Path('values.lsrk').write_text(code)
    verify=run('verify',laser,'verify','values.lsrk','--lean',rung=1)
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    shutil.rmtree('abi',ignore_errors=True)
    run('native',laser,'build','values.lsrk','--release','--lean','--static-lib','libvalues.a','--emit-abi','abi',rung=1)
    if not standalone:
        rust_values=(tree/'contract/lower/src/values.rs').read_text()
        start=rust_values.index('fn target_literal(')
        Path('target.rs').write_text(rust_values[start:rust_values.index('\n}',start)+2])
        shutil.copy(here/'bench.rs',work)
        run('bench_build','rustc','--edition=2024','-O','bench.rs','-L','.','-l','static=values')
        if bench:
            print(run('samples',sys.executable,here/'bench.py'))
            sys.exit()
        generated=int(run('generated','./bench').split()[1])
        assert generated>=1000000
    suite=code+replay(groups)
    # A declaration that disappears from the focused suite has no direct
    # or transitive test caller. The ABI bypasses separately check runtime use.
    def functions(text):
        return set(re.findall(r'^(?:pub )?fn (\w+)\(',text,re.M))
    owned=functions('\n'.join(p.read_text() for p in sources(src)))
    missing=owned-functions(focus(suite))
    assert not missing,missing
    Path('parity.lsrk').write_text(suite)
    def test_report(label,path,refuse=False):
        log=run(label,laser,'test',path,'--json','--native-timeout-ms','3600000',refuse=refuse)
        report=json.loads(log)
        assert report['test_report_version']==2 and report['entry_errors']==0
        assert report['arms']==['native-o3','native-asan-ubsan','pilot']
        entry,=report['entries']
        assert entry['path']==path and entry['status']=='complete' and entry['error'] is None
        names=re.findall(r'^(?:pub )?fn (test_\w+)\(',Path(path).read_text(),re.M)
        assert names and sorted(t['name'] for t in entry['tests'])==sorted(names)
        states=collections.Counter(t['status'] for t in entry['tests'])
        assert states['passed']+states['failed']==len(names)
        assert states['passed']==report['passed'] and states['failed']==report['failed']
        assert report['ok']==(not refuse) and bool(report['failed'])==refuse
        if refuse:
            assert any(t['status']=='failed' and t['name'].startswith('test_cl_values_') for t in entry['tests'])
        else:
            print('Three-arm parity',report['passed'],'/',len(names),flush=True)
        return names
    names=test_report('parity','parity.lsrk')
    n=len(names)
    Path('suite.lsrk').write_text(suite.replace('pub fn test_cl_values_', '@export_abi\npub fn test_cl_values_'))
    run('wasm',laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
        *[a for name in names for a in ('--wasm-export','laser_'+name)])
    print(run('wasm_tests','node',here/'wasm.js',str(n)))
    if standalone:
        print('K-only verified', approved, total-approved, 'source', sha(code.encode()))
        sys.exit()
    # One mutation job runs alongside the two-job Cargo overlay. The
    # mutation driver only reads the pinned inputs and uses private copies.
    with ThreadPoolExecutor(max_workers=1) as pool:
        sweep=pool.submit(mutations,src,work,*inputs(src,code,raw,groups,replay,focus))
        seeds=[
            ('role','or c==40 or c==41:', 'or c==40:'),
            ('role','    start=14\n','    start=13\n'),
            ('guard','let pct=s.len>0 and s[s.len-1]==37','let pct=v.len>0 and v[v.len-1]==37'),
            ('abs',r'\x90\x93\x94\x9f"',r'\x90\x93\x94\xa0"'),
            ('edit','if s.len!=0 and s[0]==45: i=1','if false: i=1'),
            ('metric','not written or kind!=1 or sc_named(text)==SC_NONE','not written or sc_named(text)==SC_NONE'),
            ('guard','if row==174:', 'if row==175:'),
            ('field','if allowed or first==0:', 'if allowed and first==0:'),
            ('describe','if code==39: return cl_put','if code==40: return cl_put'),
            ('grid','let take_it=replies[p]==1','let take_it=replies[p]==0'),
            ('admit','if prop==45 and ty==4:', 'if prop==45 and ty==3:'),
            ('flex','if num==3: return cl_values_edit', 'if num==4: return cl_values_edit'),
            ('number','if exp>=1086', 'if exp>=1085'),
            ('arms','if rows[binding*5]==4: resolved=true','if true: resolved=true'),
            ('position','if a>b or b>text.len or count>(rows.len-p)/3:', 'if a>b or b>text.len and count>(rows.len-p)/3:'),
            ('box','if row<=last:', 'if row<last:'),
            ('role','if kind==5: return 0','if kind==4: return 0'),
            ('edit','>=4.0:', '>=3.0:'),
            ('height','if px==2:', 'if px==0:'),
            ('style','if id==253: return 6','if id==253: return 7'),
            ('position','if reason==2:', 'if reason==3:'),
            ('overflow','if own==1: return CL_VALUES_AUTO','if own==1: return CL_VALUES_HIDDEN'),
            ('arms','if kind==3 and reply==2','if kind==3 and reply==1'),
            ('prop','if ty==2: return 15','if ty==2: return 16'),
            ('metric','if not written or kind','if written or kind'),
            ('target','if c<48 or c>57','if c<=48 or c>57')]
        for i,(key,old,new) in enumerate(seeds):
            impl=code[code.index("// HTML target names"): ]
            assert impl.count(old)==1,old
            Path('fault.lsrk').write_text(focus(code[:-len(impl)]+impl.replace(old,new)+replay({key:groups[key]})))
            test_report('fault'+str(i),'fault.lsrk',refuse=True)
        info=integrate(tree,work,run)
        parser_counts,wide_bytes=generate_cases(tree,work,run)
        fault_counts=sweep.result()
    assert sha(compiler.read_bytes())==compiler_hash, 'compiler changed during check'
    evidence=dict(base=base,bindings_sha256=sha((here/'bindings.txt').read_bytes()),rung3=dict(commands=commands[3],suites=info,installed_manifest_sha256=sha((here/'adapter/installed.sha256').read_bytes())),pins=dict(exact3=env['EXACT3_PIN'],laser=env['K_PIN']),
        compiler_sha256=compiler_hash,rust=subprocess.check_output(['rustc','--version'],text=True).strip(),
        host=platform.platform(),source_sha256=sha(code.encode()),vectors_sha256=sha(raw.encode()),
        rung1=dict(commands=commands[1],approved=approved,residual=total-approved),
        rung2=dict(commands=commands[2],reachable_functions=len(owned),kmutate=fault_counts,generated_parsers=parser_counts,wide_stream_literal_bytes=wide_bytes,binding_witnesses=len((here/'bindings.txt').read_text().splitlines()),vectors={k:len(v) for k,v in groups.items()},generated_targets=generated,tests=n,wasm_tests=n,mutations_refused=len(seeds)))
    output=work/'evidence.json'
    output.write_text(json.dumps(evidence,indent=2)+'\n')
    # The parent stages a fresh directory, removing its old evidence first.
    # Leave an existing checkout's tracked evidence byte-for-byte intact.
    if not (src/'evidence.json').exists(): shutil.copy(output,src/'evidence.json')
    print('Evidence',output)
