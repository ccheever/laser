"""Preserve per-file sweep results only while their K, tests and vectors match."""
from check import *
from mutate import families
from harvest import packets
import csv

def fingerprint():
    # The focused replay prunes a complete join. Hash that join, the schema,
    # raw vendor inputs (including removed imports), and the replay builder.
    from join import parts,syntax_parts
    version=subprocess.check_output([laser,'--version'],text=True).strip()
    assert env['K_PIN'] in version
    dependencies=[root/'types.lsrk',root/'values/literals.lsrk',*sources(root/'tags')]
    dependencies.extend(root/'foundation'/(part+'.lsrk') for part in parts)
    dependencies.extend(root/'vendor/contract/syntax'/(part+'.lsrk') for part in syntax_parts)
    dependencies.extend(root/'vendor'/(k+'.lsrk') for k in vendor_deps['styles'] if k.startswith('num/'))
    dependencies.extend(root/'vendor/base'/(name+'.lsrk') for name in ('fields','text','checksum','radix','cursor','number','libm/remainder'))
    def digest(paths,base):
        return sha(json.dumps({str(p.relative_to(base)):sha(p.read_bytes()) for p in paths},sort_keys=True).encode())
    suite=[here/name for name in ['picker.tsv','replay.lsrk','limits.lsrk','mutate.py','harvest.py']]
    # Hash the actual generator functions, independently of reporting and timing code.
    import inspect
    builder=''.join(inspect.getsource(f) for f in (lit,replay,packets))
    return dict(compiler=version,joined=sha(program().encode()),shared=digest(dependencies,root),
                sources=digest([src/'sources.txt',*sources(src)],src),tests=digest(suite,src),
                builder=sha(builder.encode()),kmutate=sha(Path(shutil.which('kmutate')).read_bytes()),
                seed=41)

def read_rows(path):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows)
    return rows

def mutations(selected):
    env['CONTROLS_ROOT']=str(root)
    counts={}
    survived=[]
    # A clean target checks the committed records. A local sweep may also
    # cover a work in progress. Match the exact input subset read by main.
    cache=work/'mutations.json'
    history=json.loads((here/'mutations.json').read_text())
    local=json.loads(cache.read_text()) if cache.is_file() else {}
    # A targeted refresh must keep local results for all other modules.
    for key in local.keys()-set(selected):
        if key in families: history[key]=local[key]
    common=fingerprint()
    tool=common.pop('kmutate')
    lines=(here/'vectors.tsv').read_text().splitlines()
    refreshed=[]
    for key in selected:
        stage='heading_limits' if key=='headings' else 'fast'
        fast=sha((here/(stage+'.py')).read_bytes()+((here/'heading_limits.lsrk').read_bytes() if stage=='heading_limits' else b''))
        ops=set(families[key])
        chosen='\n'.join(line for line in lines if int(line.split('\t',1)[0]) in ops)
        inputs=dict(common,module=sha((src/(key+'.lsrk')).read_bytes()),vectors=sha(chosen.encode()))
        def matches(record):
            values=record.get('inputs',{})
            # Earlier sweeps ran only the full replay. Preserve their tool
            # identity and original suite hash with the historical results.
            return (all(values.get(k)==v for k,v in inputs.items())
                    and (values.get('fast')==fast or ('original_suite' in record and 'fast' not in values))
                    and 0<values.get('limit',0)<=40 and len(values.get('kmutate',''))==64)
        if not matches(history.get(key,{})) and matches(local.get(key,{})):
            history[key]=local[key]
        if not matches(history.get(key,{})) or 'resweep' in sys.argv:
            refreshed.append(key)
            path=work/(key+'.tsv')
            path.unlink(missing_ok=True)
            limit=8 if key in ('menus','fields','headings') else 3
            cmd='python3 -B oracle/mutate.py '+key
            smoke=f'python3 -B oracle/{stage}.py '+key
            try:
                run('faults_'+key,'kmutate',key+'.lsrk','--root','.','--fast',smoke,'--run',cmd,
                    '--max',str(limit),'--jobs','2','--seed','41','--out',path,cwd=src)
            except SystemExit:
                if not path.exists() or 'SURVIVED' not in path.read_text(): raise
            history[key]=dict(inputs=dict(inputs,limit=limit,kmutate=tool,fast=fast),
                              compiler=common['compiler'],rows=read_rows(path))
            cache.write_text(json.dumps(history,indent=2)+'\n')
        rows=history[key]['rows']
        assert len(rows)==history[key]['inputs']['limit'] and all(row['file']==key+'.lsrk' for row in rows)
        assert all(r['result'] in ('SURVIVED','refused') for r in rows)
        assert history[key]['compiler']==common['compiler']
        counts[key]=[len(rows),sum(r['result']=='refused' for r in rows)]
        for row in rows:
            if row['result']=='SURVIVED':
                print(row,flush=True)
                survived.append(tuple(row[k] for k in ('file','line','was','became')))
    (work/'mutations.json').write_text(json.dumps(history,indent=2)+'\n')
    return counts,survived,refreshed
if __name__=='__main__':print(mutations(sys.argv[1:] or list(families)))

def loan_inputs():
    # The adapter-only FFI export is appended after the production join.
    # No production body depends on it. Track its own fixed tests separately.
    common=fingerprint()
    common.pop('tests')
    common.pop('builder')
    paths=['loan_replay.py','loan_tests.lsrk','mutate.py']
    return dict(common,module=sha((here/'adapter/loans.lsrk').read_bytes()),limit=3,
                adapter=sha(adapter_program().encode()),tests={k:sha((here/k).read_bytes()) for k in paths})

def loan_mutations():
    data=loan_inputs()
    tool=data.pop('kmutate')
    path=here/'loan_mutations.json'
    history=json.loads(path.read_text()) if path.exists() else {}
    stored=history.get('inputs',{}).copy()
    old_tool=stored.pop('kmutate','')
    fresh=stored!=data or len(old_tool)!=64 or 'resweep' in sys.argv
    if fresh:
        env['CONTROLS_ROOT']=str(root)
        result=work/'loan-sweep.tsv'
        cmd='python3 -B oracle/loan_replay.py'
        run('faults_loan','kmutate','oracle/adapter/loans.lsrk','--root','.','--fast',cmd,
            '--run',cmd+' full','--jobs','2','--max','3','--seed','41','--out',result,cwd=src)
        history=dict(inputs=dict(data,kmutate=tool),rows=read_rows(result))
    rows=history['rows']
    assert len(rows)==3 and all(r['file']=='oracle/adapter/loans.lsrk' and r['result']=='refused' for r in rows)
    (work/path.name).write_text(json.dumps(history,indent=2)+'\n')
    return dict(swept_now=fresh,seeded=len(rows),refused=len(rows),sha256=sha((work/path.name).read_bytes()))
