import csv,os,sys,subprocess,re,json,shutil,hashlib,platform
from pathlib import Path
here=Path(__file__).resolve().parent
root=here.parent
lower=Path(os.environ.get('WL_LOWER',root.parent))
sys.path.insert(0,str(lower/'oracle'))
import join
env=os.environ
work=Path(env['CARGO_TARGET_DIR']).resolve()/'warning_layout'
if len(sys.argv)==1:work=work/"gate"
if sys.argv[1:2] in (['sample'],['probe']):work=work/"sample"/env.get("WL_TRIAL","trial")
if sys.argv[1:2] in (['bench'],['record'],['readers']):work=work/sys.argv[1]
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
laser=env['LASER']
# Check the shared files used by join.library(), also in a staged group.
snapshots=sorted((lower.parents[1]/'base/snapshot').glob('[0-9][0-9][0-9]'))
for name in ('fields','text','checksum','radix','cursor'):
    file=lower/'vendor/base'/(name+'.lsrk')
    match=next((v for v in reversed(snapshots)
                if (v/file.name).is_file() and (v/file.name).read_bytes()==file.read_bytes()),None)
    print('base',file.name,match.name if match else 'unpublished',flush=True)
    if not match or match!=snapshots[-1]:sys.exit('Refresh shared base before checking')

mode=sys.argv[1] if len(sys.argv)>1 else ''
source=join.import_records(join.library()+'\n'+'\n'.join(join.joined(root/f).expandtabs(2) for f in (root/'sources.txt').read_text().split()))
shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
(work/'layout.lsrk').write_text(source)
build=[laser,'build','layout.lsrk','--lean','--release','--emit-abi','abi','--static-lib','liblayout.a']
if mode=='build':
    sys.exit(subprocess.call(build,cwd=work))

cargo=['cargo','test','--offline','--locked','-p','contract-lower']
def run(cmd,tag,cwd=work):
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(tag+'.log')).write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-3000:])
        sys.exit(f'{tag} failed ({p.returncode})')
    return p.stdout

def stage(pristine=False):
    tree=Path(env['RUST_TREE']).resolve()
    with (root/'coverage.csv').open() as f:
        for row in csv.DictReader(f):
            assert (tree/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines']),row
            assert row['kind']=='src' or row['status']!='complete',row
    ref=work/'rust'
    if ref.exists(): shutil.rmtree(ref)
    shutil.copytree(tree,ref,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    if pristine:return ref
    src=ref/'contract/lower/src'
    w=src/'warnings'
    shutil.copyfile(here/'adapter/projection.rs',w/'projection.rs')
    shutil.copyfile(here/'adapter/view.rs',w/'view.rs')
    with (src/'warnings.rs').open('a') as f:f.write('\nmod projection;\n')
    shutil.copyfile(here/'adapter/checked.rs',w/'checked.rs')
    shutil.copyfile(here/'adapter/drag.rs',w/'drag.rs')
    return ref,src,w

from adapter import integrate
if mode=='bench':
    import bench
    run(build,'build')
    bench.benchmark(work,run,stage);sys.exit()
if mode=="integration":
    run(build,'build')
    integrate.test(work,run,stage);sys.exit()

reader_cmd=cargo+['--lib','--config','profile.test.package.contract-lower.opt-level=2',
    '--config','profile.test.package.contract-syntax.opt-level=2',
    '--config','profile.test.package.exact-kernel-style.opt-level=2',
    '--config','profile.test.package.contract-types.opt-level=2',
    'warnings::harvest::generated_readers','--','--exact']
def readers(ref,w):
    # A test-only bridge calls the private original without altering its body.
    with (w/'transform_drag.rs').open('a') as f:f.write("""
#[cfg(test)]
pub(super) fn oracle_rows(attrs: &[Attr], styles: &[StyleDecl]) -> Vec<Attr> {
    rows("box", attrs, styles).unwrap()
}
""")
    shutil.copyfile(here/'readers.rs',w/'readers.rs')
    with (w/'harvest.rs').open('a') as f:f.write('\n#[cfg(test)] include!("readers.rs");\n')
    path=work/'readers.txt'
    path.unlink(missing_ok=True)
    env['WL_READERS']=str(path)
    log=run(reader_cmd,'readers',ref)
    assert 'generated_readers ... ok' in log
    counts={}
    borders=[]
    for line in path.read_text().splitlines():
        fields=line.split()
        if fields[0]=='seed':seed=int(fields[1])
        if fields[0]=='border':borders.append(int(fields[1]))
        if fields[0]=='op':
            _,op,n,nonempty=fields
            counts[op]=dict(cases=int(n),nonempty=int(nonempty))
            assert int(n)>=1_000_000 and int(nonempty)>0
    assert set(counts)==set(counts_by_op)-{'1'}
    print('reader comparisons',counts,flush=True)
    return dict(seed=seed,by_op=counts,border_tokens=borders)
counts_by_op={l.split('\t')[0] for l in (here/'vectors.tsv').read_text().splitlines()}
if mode=='readers':
    run(build,'build')
    ref,src,w=stage()
    integrate.link(work,ref,src,w,forward=False)
    shutil.copyfile(here/'harvest.rs',w/'harvest.rs')
    (w/'edits_cases.rs').write_text(json.dumps(re.findall(r'edit\("([0-9.]+)"\)',(src/'edits.rs').read_text())))
    with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] mod harvest;\n')
    readers(ref,w);sys.exit()

generated=work/'generated.txt'
def harvest():
    ref,src,w=stage()
    if mode=='':
        integrate.link(work,ref,src,w,forward=False)
        shutil.copyfile(here/'generated.rs',w/'generated.rs')
        with (w/'projection.rs').open('a') as f:f.write('\n#[cfg(test)] include!("generated.rs");\n')
        generated.unlink(missing_ok=True)
        env['WL_GENERATED']=str(generated)
    shutil.copyfile(here/'harvest.rs',w/'harvest.rs')
    inputs=re.findall(r'edit\("([0-9.]+)"\)',(src/'edits.rs').read_text())
    assert inputs
    (w/'edits_cases.rs').write_text(json.dumps(inputs))
    path=src/'warnings.rs'
    original=path.read_text()
    path.write_text(path.read_text().replace('line_height::multiplier(', 'harvest::line(')+'\nmod harvest;\n')
    calls=path.read_text().replace('pub(crate) use width::horizontal_flex;', 'pub(crate) use harvest::axis as horizontal_flex;')
    for name,op in [('width::width_padding',2),('container::flex_on_block',3),('scroll_bound::scroll_grows',4)]:
        calls=calls.replace(name+'(',f'harvest::visit({op},')
    path.write_text(calls.replace('width::text_px_width(', 'harvest::text(').replace('fixed_beside::fixed_beside(', 'harvest::fixed('))
    path.write_text(path.read_text().replace('rows::row_lookup(', 'harvest::row(').replace('geometry::unnamed(', 'harvest::geo(').replace('transform::owners(', 'harvest::owners(').replace('transform_drag::check(', 'harvest::visit(12,'))
    path.write_text(path.read_text().replace('width::rows(', 'harvest::rows(').replace('width::last(', 'harvest::last('))
    header=w/'routeless_header.rs'
    original_header=header.read_text()
    header.write_text(original_header.replace('use super::width::{last, rows};','use super::harvest::{last, rows};'))
    out=work/'capture.tsv'
    out.unlink(missing_ok=True)
    env['WL_CAPTURE']=str(out)
    log=run(cargo,'reference',ref)
    assert 'layout_cases ... ok' in log
    if mode=='':
        global reader_results
        # Keep the generated run independent of the call-site capture.
        path.write_text(original+'\n#[cfg(test)] mod harvest;\n')
        header.write_text(original_header)
        del env['WL_CAPTURE']
        reader_results=readers(ref,w)
    raw=''.join(sorted(set(out.read_text().splitlines(True))))
    (work/'vectors.tsv').write_text(raw)
    print(len(out.read_text().splitlines()),'calls',len(raw.splitlines()),'distinct',flush=True)
    return raw

if mode=='':
    native=run(build,'build')
vectors=here/'vectors.tsv'
if mode not in ('k','replay','faults','sample','probe'):
    raw=harvest()
    if mode=='record': sys.exit()
    assert raw==vectors.read_text(),'Reference drift'
    seed,visits,refused,decimals,invalid=map(int,generated.read_text().split())
    assert min(visits,refused,decimals)>=1_000_000 and 0<invalid<decimals
    cases=dict(seed=seed,layout=visits,malformed=refused,decimals=decimals,decimal_errors=invalid)
    print('generated',cases,flush=True)
else: raw=vectors.read_text()

def lit(s):return 'b"'+''.join(f'\\x{b:02x}' for b in bytes.fromhex(s))+'"'
def suite(raw):
    import struct
    tests=(here/'tests.lsrk').read_text()
    counts={}
    batches=[]
    data=bytearray()
    for i,line in enumerate(raw.splitlines()):
        op,d,expected=line.split('\t')
        if expected=='-':expected=''
        counts[op]=counts.get(op,0)+1
        if data and (i%64==0 or len(data)>32000):
            batches.append(data)
            data=bytearray()
        data.extend(struct.pack('<III',int(op),len(d)//2,len(expected)//2))
        data.extend(bytes.fromhex(d+expected))
    batches.append(data)
    for i,data in enumerate(batches):
        tests+=f'\npub fn test_cl_wl_{i}() -> bool:\n  facets no_gc, fuel\n  return cl_wl_batch({lit(data.hex())})\n'
    return tests,counts

if mode=="probe":
    import probe
    probe.replay(work,here,source,raw,lit,run);sys.exit()
if mode=="sample":
    raw=''.join(line for line in raw.splitlines(True) if line.split('\t')[0] in sys.argv[2:])
    assert raw
if mode=="faults":
    import faults
    print(faults.refuse(work,laser,source,raw,suite));sys.exit()
tests,counts=suite(raw)
import edge
tests+=edge.tests(raw,lit)
(work/'tests.lsrk').write_text(source+'\n'+tests)
test=[laser,'test','tests.lsrk','--pilot-fuel','200000000']
log=run(test,'tests')
print(log[-300:],flush=True)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
assert passed==total>0 and '3-arm parity' in log
if mode in ('replay','sample'):sys.exit()
if mode=='k':native=run(build,'build')
approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',native).groups())
wasmtests=tests.replace('pub fn test_', '@export_abi\npub fn test_')
(work/'wasm.lsrk').write_text(source+'\n'+wasmtests)
names=re.findall(r'pub fn (test_cl_\w+)',tests)
wasm=[laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',*[item for name in names for item in ('--wasm-export','laser_'+name)]]
wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',run(wasm,'wasm')).groups())
print(run(['node',here/'wasm.js',str(total)],'node'))
if mode=='k':sys.exit()
def digest(s):return hashlib.sha256(s).hexdigest()
evidence=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],host=platform.platform(),
    rust=run(['rustc','--version'],'rustc').strip(),compiler_sha256=digest(Path(laser).read_bytes()),
    source=digest(source.encode()),vectors=digest(raw.encode()),types=digest((work/'types.lsrk').read_bytes()),
    rung1=dict(commands=[' '.join(['laser']+c[1:]) for c in (build,wasm)],approved=approved,residual=sites-approved,wasm_approved=wa,wasm_residual=wt-wa),
    rung2=dict(commands=[' '.join(cargo),' '.join(reader_cmd),' '.join(['laser']+test[1:]),'node oracle/wasm.js '+str(total)],vectors=counts,tests=total,wasm=total))
evidence['rung2'].update(generated=cases,readers=reader_results,calls=len((work/'capture.tsv').read_text().splitlines()),distinct=len(raw.splitlines()))
evidence['rung2']['commands'].append('laser test faults.lsrk --pilot-fuel 200000000')
import faults
evidence['rung2']['refused']=faults.refuse(work,laser,source,raw,suite)
evidence['rung3']=integrate.test(work,run,stage)
report=json.dumps(evidence,indent=2)+'\n'
(work/'evidence.json').write_text(report)
# The aggregate check explicitly removes this file in its disposable stage.
if not (root/'evidence.json').exists():
    (root/'evidence.json').write_text(report)
