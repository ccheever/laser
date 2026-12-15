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
abi = work / 'abi'
abi.mkdir(exist_ok=True)
mode = sys.argv[1] if len(sys.argv) > 1 else "all"
ref = rust / 'engine/core-engine/src/style_snapshot'
vectors = Path('oracle/vectors.jsonl')


def run(*args, cwd=root, reject=False):
    p = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    if reject and p.returncode and "FAIL test_ce_" in p.stdout+p.stderr:
        return p.stdout
    if p.returncode or reject:
        print((p.stdout+p.stderr)[-3500:])
        raise RuntimeError(f"unexpected exit {p.returncode} from {args[:3]}")
    return p.stdout


def harvest():
    # Link the unmodified engine. Include the private reference module
    # separately for observations that its public API doesn't expose.
    src = work/'stock'
    src.mkdir(exist_ok=True)
    for name in ('index.rs','mod.rs'):
        shutil.copy(ref/name, src/name)
    for name in ('harvest.rs','rows.rs'):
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
    deps = ['exact_core_engine','contract','exact_plan','exact_core_eval','serde_json']
    run('rustc','--edition=2021',src/'harvest.rs','-o',src/'harvest',
        *[v for d in dirs for v in ('-L',d)],
        *[v for d in deps for v in ('--extern',d+'='+libs[d])])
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


def source(part):
    return (Path(os.environ.get('CE_TYPES','../types.lsrk')).read_text()
            + '\n' + Path(part+'.lsrk').read_text())


def tests(part):
    text = Path('oracle/'+part+'_test.lsrk').read_text()
    labels = {'index':'n a data d e p'}
    for i,line in enumerate(vectors.read_text().splitlines()):
        tag,*args=json.loads(line)
        if tag not in labels or tag!=part:
            continue
        params=', '.join(k+': '+literal(v) for k,v in zip(labels[tag].split(),args,strict=True))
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
        dest=['-o',work/(name+'.wasm')] if arch=='wasm32' else [
            '--emit-abi',abi,'--static-lib',abi/('lib'+name+'.a')]
        run(laser,'build',src,*opts,'--release',*dest)
    print(part,record)
    return record


mutations={'index':[('stable ties','+4]<=order','+4]<order'),
                    ('first each','each[parent-1]==0','each[parent-1]!=0')]}


def replay(part):
    src=work/('replay_'+part+'.lsrk')
    code=source(part)
    cases=tests(part)
    src.write_text(code+cases)
    out=run(laser,'test',src)
    print(out.strip())
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',out).groups())
    assert a==b and a>0
    wasm=src.with_suffix('.wasm')
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm,
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    assert int(run('node','oracle/wasm.js',wasm))==a
    refused=[]
    for label,before,after in mutations[part]:
        assert code.count(before)==1
        src.write_text(code.replace(before,after)+cases)
        run(laser,'test',src,reject=True)
        refused.append(label)
    src.write_text(code+cases)
    return dict(passed=a, wasm=a,refused=refused)


def main():
    if mode=='harvest':
        harvest()
        return
    parts=['index']
    if mode=='test':
        part=sys.argv[2]
        src=work/('mutant_'+part+'.lsrk')
        src.write_text(source(part)+tests(part))
        print(run(laser,'test',src))
        return
    if mode=='bench':
        build('index')
        run('rustc','-O','--edition=2021','oracle/bench.rs','-L',abi,
            '-lstatic=snapshot_index','-o',work/'bench')
        print(run(work/'bench'))
        return
    one={'commands':['laser verify snapshot_PART.lsrk --lean --target=ARCH --json',
                     'laser build snapshot_PART.lsrk --lean --target=ARCH --release (native ABI archive or wasm)']}
    two={'commands':['laser test replay_PART.lsrk (also each seeded mutation)',
                     'laser build replay_PART.lsrk --lean --target=wasm32 --release',
                     'node oracle/wasm.js replay_PART.wasm']}
    for part in parts:
        one[part]=build(part)
        if mode!='k':
            two[part]=replay(part)
    if mode in ('k','replay'):
        return
    two['commands'] += [harvest(),'rustc --edition=2021 harvest.rs with cargo artifacts','stock/harvest']
    digest=hashlib.sha256()
    for row in csv.DictReader(open('coverage.csv')):
        data=(rust/row['rust_path']).read_bytes()
        assert data.count(b'\n')==int(row['rust_lines'])
        digest.update(data)
    pin=Path(os.environ.get('KPORT','..'))/'exact3-pin'
    report=dict(host=platform.platform(),rustc=run('rustc','--version').strip(),
                compiler=run('git','-C',Path(laser).resolve().parent,'rev-parse','HEAD').strip(),
                exact3=pin.read_text().strip() if pin.exists() else run('git','rev-parse','HEAD',cwd=rust).strip(),
                source_sha256=digest.hexdigest(),vectors=len(vectors.read_text().splitlines()),
                rungs={1:one,2:two})
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__=='__main__':
    main()
