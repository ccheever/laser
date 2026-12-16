"""Independent, append-only joins for rows added after the original sweep."""
import csv
from hashlib import sha256
import json
from pathlib import Path
import re
import shutil
import check as c
from join import join

def modules():
    return (c.here/'EXTENSIONS').read_text().split()


def source(root,through=None):
    text=join(c.here,root)
    for name in modules():
        header=c.oracle/(name+'.imports')
        if header.exists():
            for line in header.read_text().splitlines():
                if line.startswith('from "shared.lsrk" import '):
                    text=text.replace('from "shared.lsrk" import ',line+', ')
                else:
                    text=line+'\n'+text
        if name==through:
            return text+'\n'
        text+='\n'+(c.here/name).read_text().expandtabs(2)
    assert through is None
    return text


def snapshots():
    newest=max((c.here.parents[2]/'base/snapshot').glob('[0-9]*'))
    files={}
    for path in sorted((c.here/'vendor/base').rglob('*.lsrk')):
        name=path.relative_to(c.here/'vendor/base')
        assert path.read_bytes()==(newest/name).read_bytes(), str(name)
        files[str(name)]=newest.name
        print('base',name,newest.name)
    c.evidence['base']=files
    c.save()


def vectors(name):
    return c.oracle/(Path(name).stem+'.tsv')


def vector_bytes(name):
    # A dash denotes an empty field on disk. Hash the original canonical
    # bytes with zero-length fields. The fast stage consumes the generated
    # tests, whose independent byte hash must also remain unchanged.
    lines=[]
    for line in vectors(name).read_text().splitlines():
        kind,*fields=line.split('\t')
        lines.append('\t'.join([kind,*('' if x=='-' else x for x in fields)])+'\n')
    return ''.join(lines).encode()


def cases(name):
    src=''
    for i,line in enumerate(vector_bytes(name).decode().splitlines()):
        kind,x,y,answer=line.split('\t')
        a,b,v=map(bytes.fromhex,(x,y,answer))
        ident=f'test_cli_targets_{kind}_generated_{i}'
        src+=f'\n@export_abi\npub fn {ident}() -> bool:\n'
        if kind in ('bad_metadata','bad_interface_rows','bad_provider_rows'):
            src+='  var dst: FixedArray[u8,64]=fixed_new()\n'
            src+=f'  return cli_targets_{kind[4:]}(s: {c.literal(a)},edit dst: dst.as_mut_slice())== -2\n'
            continue
        if kind=='bad_admission':
            src+='  var dst: FixedArray[u8,2048]=fixed_new()\n'
            src+=f'  return cli_targets_admission(s: {c.literal(a)},plan: {c.literal(b)},edit dst: dst.as_mut_slice())== -2\n'
            continue
        if kind in ('declares','needs_tags','complete'):
            arg=','.join(str(z) for z in a) if kind=='complete' else c.literal(a)
            if kind=='complete':
                arg=f'edges: {a[0]},refused: {a[1]},diagnostics: {a[2]}'
            src+=f'  return cli_targets_{kind}({arg})=={str(v==bytes([1])).lower()}\n'
            continue
        args={'relative':'app: A,source: B','portable_path':'path: A','admission':'s: A,plan: B'}.get(kind,'s: A')
        args=args.replace('A',c.literal(a)).replace('B',c.literal(b))
        assert len(v)<=2048
        src+=f'  var dst: FixedArray[u8,2048]=fixed_new()\n'
        src+=f'  if cli_targets_{kind}({args},edit dst: dst.as_mut_slice())!={len(v)}: return false\n'
        src+=f'  return dst.as_slice().eq_at(0,{c.literal(v)})\n'
    return src


def sweep(name):
    root=c.work/('sweep-'+name)
    root.mkdir(exist_ok=True)
    (root/'prefix').write_text(source(root,name))
    (root/'tests').write_text(cases(name))
    for f in (c.here/name,c.oracle/'fast.py',c.oracle/'wasm.js'):
        shutil.copyfile(f,root/f.name)
    inputs=[root/f for f in ('prefix','tests',name,'fast.py','wasm.js','shared.lsrk','diagnostics.lsrk')]
    files={p.name:sha256(p.read_bytes()).hexdigest() for p in inputs}
    files[vectors(name).name]=sha256(vector_bytes(name)).hexdigest()
    for path in sorted((c.here/'vendor').rglob('*.lsrk')):
        files[str(path.relative_to(c.here))]=sha256(path.read_bytes()).hexdigest()
    key=dict(compiler=c.pin,reference=c.evidence['exact3_pin'],files=files)
    cache=c.oracle/(name+'.mutations.json')
    old=json.loads(cache.read_text()) if cache.exists() else {}
    if old.get('inputs')!=key:
        table=c.work/(name+'.tsv')
        table.unlink(missing_ok=True)
        cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 fast.py '+name
        args=['kmutate',name,'--root','.','--fast',cmd,'--run',cmd+' native',
              '--max','12','--seed','1','--timeout','240','--jobs','2','--out',table]
        c.run(2,'sweep_'+name,args,cwd=root,audit=True)
        old=dict(inputs=key,rows=list(csv.DictReader(table.open(),delimiter='\t')))
        cache.write_text(json.dumps(old,indent=2)+'\n')
    rows=old['rows']
    assert rows and len(rows)<=40
    refused=sum(r['result']=='refused' for r in rows)
    c.evidence.setdefault('sweeps',{})[name]=dict(inputs=key,mutations=len(rows),refused=refused)
    c.save()
    print(name,refused,'refused of',len(rows))
    assert refused==len(rows), [r for r in rows if r['result']!='refused']
