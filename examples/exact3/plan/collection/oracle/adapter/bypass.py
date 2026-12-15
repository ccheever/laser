"""An omitted binding must break an otherwise successful caller."""
import json
import os
from pathlib import Path
import resource
import subprocess

resource.setrlimit(resource.RLIMIT_CORE,(0,0))
work=Path.cwd()
libs=[Path(p) for line in (work/'negative.log').read_text().splitlines() if line.startswith('{')
      for p in json.loads(line).get('filenames',[]) if p.endswith('.rlib')]
library,=[p for p in libs if p.name=='libexact_plan.rlib']
deps=['-Ldependency='+str(p) for p in sorted({p.parent for p in libs}|{work})]
(work/'cases.rs').write_text('''use exact_plan::collection::*;
fn main() {
    assert!(served_graphql_pointer("/selected"));
    assert_eq!(parse_field_pointer("/a~1b/~0").unwrap(),["a/b","~"]);
    let wires=std::fs::read("accepted.bin").unwrap();
    let n=u32::from_le_bytes(wires[4..8].try_into().unwrap()) as usize;
    let opened=CollectionPlan::decode_extended(&wires[8..8+n],Admission::Open).unwrap();
    let bytes=CollectionPlan::encode(opened.plan(),std::slice::from_ref(opened.declaration())).unwrap();
    assert_eq!(CollectionPlan::decode_extended(&bytes,Admission::Open).unwrap(),opened);
}
''')
subprocess.run([os.environ['PLAN_RUSTC'],'--edition=2021','-Cpanic=abort','-O','cases.rs',
                '--extern','exact_plan='+str(library),'--extern','plan_collection_k=libplan_collection_k-negative.rlib',
                *deps,'-o','cases'],check=True)
codes={}
for name in ['','plan_guard_check','plan_guard_pointer','plan_collection_served_graphql_pointer']:
    p=subprocess.run(['./cases'],env=dict(os.environ,PLAN_SKIP=name),capture_output=True,text=True)
    if name:
        assert p.returncode and f'omitted {name}\n' in p.stderr and 'panicked at' in p.stderr,(name,p.stderr)
        codes[name]=p.returncode
    else:
        assert p.returncode==0,p.stderr
(work/'refusals.json').write_text(json.dumps(codes))
