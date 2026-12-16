"""Audit vectors replayable in isolation or alongside the storage graph."""
import hashlib, json, os, shutil, struct, subprocess, sys, tempfile
from pathlib import Path

oracle = Path(__file__).resolve().parent
cases = oracle/'regressions'
src = oracle.parent
root = src.parent
stems = ('cache','confined','local')

def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def assertions(stem):
    rows = (cases/(stem+'.jsonl')).read_text().splitlines()
    tests = []
    for raw in rows:
        if stem=='cache':
            name,age,valid,want = json.loads(raw)
            expr = f'xtc_cache_stale(name: {literal(name.encode())},elapsed: {age},valid: {str(valid).lower()})=={str(want).lower()}'
        elif stem=='confined':
            path,kind,size,n,error = json.loads(raw)
            assert path=='app.json' and kind==2
            if error: assert error[0]=='toolchain.app-invalid' and error[2] is None
            text = error[1] if error else ''
            header = struct.pack('<BQ',kind,0)+path.encode()
            expr = f'xtc_audit_app(input: {literal(header)},size: {size},expected: {n},reason: {literal(text.encode())})'
        else:
            origin,airgapped,want = json.loads(raw)
            expr = f'xtc_local_require_origin(origin: {literal(origin)},debug: false,airgapped: {str(airgapped).lower()})=={str(want).lower()}'
        tests.append(expr)
    return tests

def code(stem):
    helper = cases/(stem+'.lsrk')
    body = helper.read_text() if helper.exists() else ''
    if stem=='confined':
        # Share the actual protocol probes with the main replay.
        for file,first,last in [('replay','xtc_storage_row','test_xtc_storage_private'),
                                ('replay','xtc_storage_reuse','xtc_storage_winpath'),
                                ('replay','xtc_storage_prefix_limit','xtc_stamp_loans'),
                                ('edges','xtc_edge_reply','xtc_edge_message')]:
            text = (oracle/(file+'.lsrk')).read_text()
            body += '\n'+text[text.index('fn '+first+'('):text.rindex('\n',0,text.index('fn '+last+'('))]+'\n'
    tests = assertions(stem)
    if helper.exists() and 'fn xtc_audit_extra(' in body:
        tests.append('xtc_audit_extra()')
    for index,expr in enumerate(tests):
        body += f'\npub fn test_xtc_audit_{index}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n'
    body += '\n@export_abi\npub fn xtc_probe() -> u32:\n\tfacets no_gc, fuel\n'
    for i in range(len(tests)):
        body += f'\tif not test_xtc_audit_{i}(): return {i+1}\n'
    return body+'\treturn 0\n',len(tests)

def bundle(d,stem):
    for f in [root/'types.lsrk',root/'shared/lease.lsrk',root/'shared/parent/xtc_parent.lsrk',*(root/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(f,d/f.name)
    imports = (src/'imports.lsrk').read_text().splitlines()[0]+'\n'
    include = {'cache':['cache'],'local':[],'confined':['leases','confined']}
    if stem!='cache':
        imports = imports.split(', XtcStampNanos')[0]+'\n'
    pieces = [(src/(name+'.lsrk')).read_text() for name in ['local',*include[stem]]]
    pieces[0] = pieces[0].replace('import XtcIdentity, XtcSpan', 'import XtcIdentity, XtcPlace'+(', XtcSpan' if stem=='confined' else ''))
    if stem=='local':
        pieces[0] = pieces[0].replace('import base_compare, base_validate','import base_validate')
    return imports+'\n'.join(line for s in pieces for line in s.splitlines() if line.startswith('from '))+'\n'+'\n'.join(line for s in pieces for line in s.splitlines() if not line.startswith('from '))+'\n'

def replay(stem,full=False,edit=None):
    tmp = Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage/tmp'
    tmp.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=tmp) as td:
        d = Path(td)
        implementation = bundle(d,stem)
        if edit:
            before,after = edit
            assert implementation.count(before)==1
            implementation = implementation.replace(before,after)
        # The full join has other UTF-8 consumers. Keep the minimal
        # module compilable when the audit drops its only use (M10).
        if implementation.count('base_validate')==1:
            implementation = implementation.replace('import base_compare, base_validate\n','import base_compare\n')
            implementation = implementation.replace('from "text.lsrk" import base_validate\n','')
        body,n = code(stem)
        if edit and stem=='confined':
            # Report the oversized input itself even if the mutant
            # already requests too many bytes at exact fit.
            a = '\tif not test_xtc_audit_0(): return 1\n'
            b = '\tif not test_xtc_audit_1(): return 2\n'
            assert a+b in body
            body = body.replace(a+b,b+a)
        source = implementation+body
        (d/'probe.lsrk').write_text(source)
        def run(*args):
            r = subprocess.run(args,cwd=d,capture_output=True,text=True)
            if r.returncode: raise RuntimeError((r.stdout+r.stderr)[-1500:])
            return r.stdout
        laser = os.environ['LASER']
        run(laser,'build','probe.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=2097152','-o','probe.wasm')
        index = int(run('node','-e',"""const {exports:m}=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('probe.wasm')))
m.memory.grow(1)
const p=m.__heap_base.value
const st=m.laser_xtc_probe(p)
if(st)throw Error('trap '+st)
console.log(new DataView(m.memory.buffer).getUint32(p,true))"""))
        if edit:
            assert 1<=index<=n,(stem,edit,index)
            return index
        assert index==0,(stem,'storage assertion',index)
        if full:
            r=json.loads(run(laser,'test','probe.lsrk','--json'))
            assert r['ok'] and r['passed']==n and [(e['path'],e['status']) for e in r['entries']]==[('probe.lsrk','complete')],r
        return dict(tests=n,vectors=len(assertions(stem)),source=hashlib.sha256(source.encode()).hexdigest())

if __name__=='__main__':
    print(replay(sys.argv[1],'--full' in sys.argv))

# Isolate each edited K module so a failure must come from its own
# assertion, not from a receipt check, build error or the Cargo suites.
def audit_replay(full):
    edits = {
        'cache': ('M8','name.len>=6','name.len>6'),
        'confined': ('M4','if kind==2: j[19]=1048576','if kind==2: j[19]=1048577'),
        'local': ('M10','base_validate(origin)==as_u64(origin.len) and xtc_local_located(origin)','xtc_local_located(origin)'),
    }
    results = {}
    for stem in stems:
        row = replay(stem,full)
        if full:
            name,old,new = edits[stem]
            row['mutation']=name
            row['refused_at']=replay(stem,edit=(old,new))
            assert row['refused_at']<=row['vectors'],row
        results[stem]=row
        print('storage audit replay',stem,row,flush=True)
    return results
