"""Stable identities for arbitrary name bytes and Unix Path keys."""
import csv,hashlib,json,re,shutil
from pathlib import Path

def generate(raw):
    out=[]
    for i,line in enumerate(raw.splitlines()):
        mode,blob,ends,ids,order=line.split('\t')
        ends,ids,order=map(json.loads,(ends,ids,order))
        n=len(ends)
        out.append(f'pub fn test_cli_key_vector_{i}() -> bool:')
        for name in ('ends','ids','order'):
            out.append(f'\tvar {name}: FixedArray[u32,{max(n,1)}]=fixed_new()')
        for j,end in enumerate(ends):
            if end: out.append(f'\tends[{j}]={end}')
            out.extend([f'\tids[{j}]=4294967295',f'\torder[{j}]=4294967295'])
        value=''.join(f'\\x{v:02x}' for v in bytes.fromhex(blob))
        out.append(f'\tlet n=cli_import_ids(paths: {mode},bytes: b"{value}",ends: ends.as_slice().take({n}),edit ids: ids.as_mut_slice(),edit order: order.as_mut_slice())')
        for name,values in [('ids',ids),('order',order)]:
            for j,v in enumerate(values): out.append(f'\tif {name}[{j}]!={v}: return false')
        out.append(f'\treturn n=={len(order)}')
    return '\n'.join(out)+'\n'

def cases(folder):
    out=(folder/'name_table_test.lsrk').read_text()+generate((folder/'keys.tsv').read_text())
    (folder/'keys_cases.txt').write_text(out)
    (folder/'keys_test.lsrk').write_text((folder/'name_table.lsrk').read_text()+'\n'+out)
    return re.findall(r'^pub fn (test_cli_\w+)\(',out,re.M)

def stage(folder):
    files=['name_table.lsrk','name_table_test.lsrk','shared.lsrk','text.lsrk','workspace_policy.lsrk',
           'keys.tsv','keys.rs','keys.py']
    return {p:hashlib.sha256((folder/p).read_bytes()).hexdigest() for p in files}

def sweep(folder,dest):
    import os, subprocess
    cases(folder)
    fast='cat name_table.lsrk name_table_test.lsrk > fast.lsrk && "$LASER" test fast.lsrk'
    replay='cat name_table.lsrk keys_cases.txt > all.lsrk && "$LASER" test all.lsrk'
    compare=('"$LASER" build name_table.lsrk --release --lean --emit-abi abi --static-lib libname_table.a'
             ' && rustc --edition=2024 -O keys.rs -L native=. -l static=name_table -o compare && ./compare 15000')
    prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    args=['kmutate','name_table.lsrk','--root','.', '--jobs','2','--max','40','--seed','1','--timeout','180',
          '--out',str(dest/'keys-audit.tsv'),'--fast',prefix+fast,'--run',prefix+fast+' && '+replay+' && '+compare]
    result=subprocess.run(args,cwd=folder)
    assert result.returncode in (0,1)
    rows=list(csv.DictReader((dest/'keys-audit.tsv').open(),delimiter='\t'))
    assert len(rows)==40
    args[args.index('--out')+1]='$WORK/keys-audit.tsv'
    data=dict(pin=os.environ['K_PIN'],inputs=stage(folder),mutations=rows,command=args,exit=result.returncode)
    (dest/'keys-audit.json').write_text(json.dumps(data,indent=2)+'\n')
    print([r for r in rows if r['result']!='refused'])
