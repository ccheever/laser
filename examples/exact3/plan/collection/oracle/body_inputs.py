"""Supply EXCL observations to the unchanged guard module and the public reader."""
from collections import Counter
import json
from pathlib import Path
import shutil

def stock(work,root,rust,output):
    oracle=root/'collection/oracle'
    wanted=json.loads((root/'oracle/fixture_hashes.json').read_text())
    inputs=work/'format-inputs'
    report=json.loads((inputs/'report.json').read_text())
    cases=Counter()
    for name in ('collection','served_extended','collection_add_id','collection_allocation'):
        assert report[name]==wanted['fixtures'][name]
        for path in sorted((inputs/name).glob('*.bin')):
            data=path.read_bytes()
            p=0
            while p<len(data):
                mode=data[p]
                p+=17
                fields=[]
                for _ in range(3):
                    n=int.from_bytes(data[p:p+4],'little')
                    p+=4
                    fields.append(data[p:p+n])
                    p+=n
                if mode in (7,8,9,10) and not fields[2]:
                    cases[fields[int(mode==10)]]+=1
    assert sum(cases.values())==wanted['declaration_blocks']['total']
    with (work/'accepted.bin').open('wb') as stream:
        for wire,n in sorted(cases.items(),key=lambda item:(len(item[0]),item[0])):
            stream.write(n.to_bytes(4,'little')+len(wire).to_bytes(4,'little')+wire)
    cargo=[json.loads(line) for line in output.splitlines() if line.startswith('{')]
    out,=[Path(row['out_dir']) for row in cargo if row.get('reason')=='build-script-executed'
          and 'exact-plan' in row['package_id']]
    gen=(out/'collection.rs').read_text()
    original=(rust/'plan/src/collection.rs').read_text()
    # The private module resolves its parent's constants and two helpers.
    # No Rust-derived data enters the K implementation.
    helpers=[gen[gen.index('const SITE_WIDTH:'):],
             next(line for line in gen.splitlines() if line.startswith('const COLLECTION_EACH:'))]
    for name in ('named','word'):
        a=original.index('fn '+name+'(')
        helpers.append(original[a:original.index('\n}',a)+2])
    (work/'body_parent.rs').write_text('\n'.join(helpers)+'\n')
    shutil.copyfile(rust/'plan/src/collection/body.rs',work/'stock_body.rs')
    shutil.copyfile(oracle/'guard.rs',work/'guard.rs')
    return len(cases)

def selected(work):
    count=0
    inputs=work/'format-inputs'
    with (work/'selected.bin').open('wb') as stream:
        for name in ('collection','served_extended','collection_add_id','collection_allocation'):
            for path in sorted((inputs/name).glob('*.bin')):
                data=path.read_bytes()
                p=0
                while p<len(data):
                    mode=data[p]
                    purpose=data[p+1]
                    p+=17
                    fields=[]
                    for _ in range(3):
                        n=int.from_bytes(data[p:p+4],'little')
                        p+=4
                        fields.append(data[p:p+n])
                        p+=n
                    if mode in (7,8,9):
                        selector={7:1,8:3,9:0}[mode]
                        wire=fields[0]
                        stream.write(bytes([selector,purpose])+len(wire).to_bytes(4,'little')+wire)
                        count+=1
    return count
