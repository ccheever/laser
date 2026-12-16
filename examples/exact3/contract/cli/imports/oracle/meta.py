from pathlib import Path
import csv,hashlib,json,os,shutil,subprocess

def stage(folder):
    inputs=['metadata.lsrk','metadata_test.lsrk','meta.py','meta_test.rs','metadata.rs']
    inputs.extend(name+'.lsrk' for name in ['fields','text','number','json','pull','radix'])
    return {k:hashlib.sha256((folder/k).read_bytes()).hexdigest() for k in inputs}

def rust_args(folder,log):
    files=[Path(p) for l in log.read_text().splitlines() if l.startswith('{') for p in json.loads(l).get('filenames',[]) if p.endswith(('.rlib','.dylib','.so'))]
    lib=next(f for f in files if f.name.startswith('libserde_json-') and f.suffix=='.rlib')
    args=['--edition=2024','-Awarnings','-O','meta_test.rs','-o','meta_test','-L','native=.','-l','static=metadata','--extern','serde_json='+str(lib)]
    for d in sorted({f.parent for f in files}): args+=['-L','dependency='+str(d)]
    (folder/'meta.args').write_text('\n'.join(args)+'\n')

def sweep(folder,dest):
    prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    fast='cat metadata.lsrk metadata_test.lsrk > fast.lsrk && "$LASER" test fast.lsrk'
    compare=('"$LASER" build metadata.lsrk --release --lean --emit-abi abi --static-lib libmetadata.a'
             ' && rustc @meta.args && ./meta_test 15000')
    args=['kmutate','metadata.lsrk','--root','.', '--jobs','2','--max','40','--seed','1','--timeout','240',
          '--out',str(dest/'metadata-audit.tsv'),'--fast',prefix+fast,'--run',prefix+fast+' && '+compare]
    result=subprocess.run(args,cwd=folder)
    assert result.returncode in (0,1)
    rows=list(csv.DictReader((dest/'metadata-audit.tsv').open(),delimiter='\t'))
    assert len(rows)==40
    args[args.index('--out')+1]='$WORK/metadata-audit.tsv'
    data=dict(pin=os.environ['K_PIN'],inputs=stage(folder),mutations=rows,command=args,exit=result.returncode)
    (dest/'metadata-audit.json').write_text(json.dumps(data,indent=2)+'\n')
    print([r for r in rows if r['result']!='refused'])
