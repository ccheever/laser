from pathlib import Path
import re, json, shlex, subprocess
from replay import literal

def public(rust,work,run,rows):
    crate=rust/'engine/core-plan'
    table=(crate/'tables/admission.in').read_text().split('    lists {')[1].split('}')[0]
    support=re.findall(r'\("([^"]+)"',table)
    body=(crate/'src/lists.rs').read_text().split('fn repairs()')[1]
    keys=re.findall(r'\(\s*"([^"]+)"',body)
    (work/'keys').write_text('\n'.join(support+['']+keys)+'\n')
    (work/'public.rs').write_bytes(Path('oracle/public.rs').read_bytes())
    args='cargo test --locked --offline --no-run --message-format=json -p exact-core-plan -p exact-core-cost'.split()
    job=subprocess.run(args,cwd=rust,text=True,stdout=subprocess.PIPE)
    rows.append(dict(command=shlex.join(args),exit=job.returncode,purpose='resolve original Cargo artifacts'))
    job.check_returncode()
    output=job.stdout
    links=set()
    library=set()
    for line in output.splitlines():
        obj=json.loads(line)
        if obj['reason']!='compiler-artifact':continue
        for path in obj['filenames']:
            if path.endswith(('.rlib','.dylib','.so')):
                links.add(Path(path).parent)
                if obj['target']['name']=='exact_core_plan':library.add(path)
    lib,=library
    paths=[item for d in sorted(links) for item in ['-L','dependency='+str(d)]]
    run(2,'rustc','--edition=2021','-O','public.rs','-L','abi','-lstatic=cplists','--extern','exact_core_plan='+lib,*paths)
    counts,result=run(2,'./public').split('\n',1)
    n,repair,lookup=map(int,counts.split())
    rows[-1].update(iterations_per_key_reader=n,repair_misses=n-repair,lookup_misses=n-lookup)
    assert n>=1_000_000 and 0<repair<n and 0<lookup<n
    assert result==Path('oracle/advice.tsv').read_text()

def advice_suite():
    lines=Path('oracle/advice.tsv').read_text().splitlines()
    view,extent=lines[0].split('\t')
    code=['@export_abi','pub fn test_cp_lists_advice() -> u32:',
          '\tvar dst:FixedArray[u8,8192]=fixed_new()',
          f'\tif CP_LISTS_VIEW!={view} or not cp_lists_equal(s:CP_LISTS_EXTENT,t:{literal(extent.encode())}): return 1']
    keys=0
    fixes=0
    slot='. Use an eager list when a row renders the enclosing component’s children'.encode()
    full=slot
    for line in lines[1:]:
        kind,name,*msg=line.split('\t')
        if kind=='lookup':
            keys+=1
            code.append(f'\tif cp_lists_lookup({literal(name.encode())})!={keys}: return {keys+1}')
        else:
            fixes+=1
            data=('. '+msg[0]).encode()
            full+=data
            code.append(f'\tif cp_lists_repair_for({literal(name.encode())})!={fixes}: return {10+fixes}')
            code.append(f'\tif cp_lists_repair(mask:{1<<fixes},selected:0,edit dst:dst.as_mut_slice().take_mut({len(data)}))!={len(data)}: return {100+fixes}')
            code.append(f'\tif not dst.as_slice().eq_at(0,{literal(data)}): return {200+fixes}')
    code+=['\tif cp_lists_lookup(b"node.Lists")!=0 or cp_lists_repair_for(b"list.window-slot")!=0: return 300',
           '\tif cp_lists_repair(mask:1,selected:65536,edit dst:dst.as_mut_slice())!=0: return 301',
           '\tif cp_lists_repair(mask:1,selected:1048576,edit dst:dst.as_mut_slice())!=0: return 302',
           '\tif cp_lists_repair(mask:3,selected:1114112,edit dst:dst.as_mut_slice().take_mut(1))!=CP_LISTS_VIEW: return 303',
           f'\tif cp_lists_repair(mask:8589934591,selected:1114112,edit dst:dst.as_mut_slice())!={len(full)}: return 304',
           f'\tif not dst.as_slice().eq_at(0,{literal(full)}): return 305','\treturn 0\n']
    return '\n'.join(code)
