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
    suite=[here/name for name in ['vectors.tsv','picker.tsv','replay.lsrk','limits.lsrk','mutate.py','harvest.py']]
    # Hash the actual generator functions, independently of reporting and timing code.
    import inspect
    builder=''.join(inspect.getsource(f) for f in (lit,replay,packets))
    return dict(compiler=version,joined=sha(program().encode()),shared=digest(dependencies,root),
                sources=digest([src/'sources.txt',*sources(src)],src),tests=digest(suite,src),
                builder=sha(builder.encode()),kmutate=sha(Path(shutil.which('kmutate')).read_bytes()),
                seed=41,limit=3)

def read_rows(path):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows and all(r['result'] in ['refused','SURVIVED'] for r in rows)
    return rows

def mutations(selected):
    env['CONTROLS_ROOT']=str(root)
    counts={}
    survived=[]
    # A clean target always seeds real faults. The committed copy is an
    # audit trail only. Reuse a local result only for the identical build.
    cache=work/'mutations.json'
    history=json.loads(cache.read_text()) if cache.is_file() else {}
    common=fingerprint()
    refreshed=[]
    for key in selected:
        inputs=dict(common,module=sha((src/(key+'.lsrk')).read_bytes()))
        if history.get(key,{}).get('inputs')!=inputs or 'resweep' in sys.argv:
            refreshed.append(key)
            path=work/(key+'.tsv')
            path.unlink(missing_ok=True)
            cmd='python3 -B oracle/mutate.py '+key
            try:
                run('faults_'+key,'kmutate',key+'.lsrk','--root','.','--run',cmd,'--max','3','--jobs','1','--seed','41','--out',path,cwd=src)
            except SystemExit:
                if not path.exists() or 'SURVIVED' not in path.read_text(): raise
            history[key]=dict(inputs=inputs,compiler=common['compiler'],rows=read_rows(path))
        rows=history[key]['rows']
        assert len(rows)==common['limit'] and all(row['file']==key+'.lsrk' for row in rows)
        assert history[key]['compiler']==common['compiler']
        counts[key]=[len(rows),sum(r['result']=='refused' for r in rows)]
        for row in rows:
            if row['result']=='SURVIVED':
                print(row,flush=True)
                survived.append(tuple(row[k] for k in ('file','line','was','became')))
    (work/'mutations.json').write_text(json.dumps(history,indent=2)+'\n')
    return counts,survived,refreshed
if __name__=='__main__':print(mutations(sys.argv[1:] or list(families)))
