"""Force an early default return in each generated binding, one at a time."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys
here=Path(__file__).resolve().parent
work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_groups'
rust=(here/'bypass.rs').read_text()
bindings=sorted(set(re.findall(r'\b(cl_\w+)\(',rust)))
abi=(work/'abi/groups.rs').read_text()
for name in bindings:
    call='    let st = unsafe { laser_'+name+'('
    assert abi.count(call)==1
    abi=abi.replace(call,'''    if std::env::args().nth(1).as_deref()==Some("'''+name+'''"){
        eprintln!("skipped '''+name+'''");
        return Ok(Default::default());
    }
'''+call)
call='    let st = unsafe { laser_cl_groups_query('
abi=abi.replace(call,'''    if std::env::args().nth(2).as_deref()==Some("skip"){
        return Ok(u32::MAX);
    }
'''+call)
(work/'instrumented.rs').write_text(abi)
shutil.copyfile(here/'bypass.rs',work/'bypass.rs')
subprocess.run(['rustc','--edition=2024','bypass.rs','-L.','-lstatic=groups','-o','bypass'],cwd=work,check=True)
subprocess.run(['./bypass'],cwd=work,check=True)
for name in bindings:
    p=subprocess.run(['./bypass',name],cwd=work,text=True,capture_output=True)
    assert p.returncode and 'skipped '+name in p.stderr and 'panicked' in p.stderr,name
print(len(bindings),'binding bypasses refused',flush=True)
# Exercise the ordinary ABI comparator on one observable answer per op.
# Include operations whose correct result is always zero. Return absence
# before the K call, then require one result mismatch for every witness.
ops=set()
witness={}
for line in (work/'all.tsv').read_text().splitlines():
    op,x,answer,data=line.split()
    ops.add(op)
    if int(answer)!=2**32-1:
        witness.setdefault(op,line)
assert ops and witness.keys()==ops
(work/'witness.tsv').write_text('\n'.join(witness.values())+'\n')
probe=(here/'abi.rs').read_text().replace('abi/groups.rs','instrumented.rs')
probe=probe.replace('        if answer==0 {','''        if std::env::args().nth(2).is_some(){ops.insert(op);n+=1;continue;}
        if answer==0 {''')
(work/'skip.rs').write_text(probe)
subprocess.run(['rustc','--edition=2024','skip.rs','-L.','-lstatic=groups','-o','skip'],cwd=work,check=True)
subprocess.run(['./skip','witness.tsv'],cwd=work,check=True)
skipped=subprocess.run(['./skip','witness.tsv','skip'],cwd=work,text=True,capture_output=True)
assert skipped.returncode and f'{len(ops)} vectors, {len(ops)} operations, {len(ops)} mismatches' in skipped.stdout
print(len(ops),'skipped operation results refused',flush=True)
if sys.argv[1:]==['record']:
    path=work/'evidence.json'
    evidence=json.loads(path.read_text())
    evidence['bypass']={'command':'python3 -B oracle/bypass.py record','refused':bindings,'skipped_operations':sorted(map(int,ops))}
    path.write_text(json.dumps(evidence,indent=2)+'\n')
