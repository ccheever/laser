"""Probe the real admission control flow at its file and compiler calls."""
import json,shutil,random,itertools
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma.rs').read_text()
    functions=src[src.index('pub(crate) fn admission('):src.index('/// The design `input` names')]
    (w/'admit.rs').write_text(functions.replace('std::fs::','').replace('from.is_file()','regular(from)'))
    shutil.copyfile(g.oracle/'admission.rs',w/'admission.rs')
    g.rustc('admission','admit-ref',deps=('serde_json',))
    rows=[]
    for mode in range(3):
        for errors in ([],[0],[1],[2,1],[1,1,2],[0,2,2],[1,0,1,2]):
            rows.append((mode,[1,0,1],0,0,errors))
    rows.append((0,[],0,0,[]))
    for op in [4,5,6,7,8,9,10,11,12,14]:
        for idx in range(4):rows.append((0,[0,1,1,0],op,idx,[]))
    (w/'admit.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_admission',['./admit-ref']).splitlines()
    out=[(g.oracle/'admission.in').read_text()]
    for i,((mode,flags,_,_,errors),line) in enumerate(zip(rows,lines,strict=True)):
        trace,indices=json.loads(line)
        encoded=bytes(v for op,idx,r in trace for v in [op,idx,r+1])
        out.append(f'\npub fn test_cli_admit_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        args=f'mode: {mode},packages: {literal(flags)},trace: {literal(encoded)},errors: {literal([int(x==1) for x in errors])},selected: {literal(indices or [])},refused: {str(indices==None).lower()}'
        out.append(f'\treturn cli_admit_check({args})\n')
    rng=random.Random(22241)
    inputs=[[tuple(rng.randrange(4) for _ in range(3)) for i in range(rng.randrange(1,20))] for j in range(43)]
    code=src[src.index('    svgs.sort_unstable();'):src.index('    svgs\n}')]
    (w/'svg.rs').write_text('''fn main(){ for line in std::fs::read_to_string("svg.ndjson").unwrap().lines(){
      let mut svgs:Vec<(u8,u8,u8)>=serde_json::from_str(line).unwrap();
      svgs.retain(|x|x.0!=0);
'''+code+'''println!("{}",serde_json::json!(svgs));}}''')
    g.rustc('svg','svg-ref',deps=('serde_json',))
    (w/'svg.ndjson').write_text(''.join(canonical(r)+'\n' for r in inputs))
    lines=g.run(2,'reference_svg',['./svg-ref']).splitlines()
    for i,(items,line) in enumerate(zip(inputs,lines,strict=True)):
        want=[items.index(tuple(v)) for v in json.loads(line)]
        out.append(f'\npub fn test_cli_svg_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_svg_check(data: {literal(bytes(sum(items,())))},want: {literal(want)})\n')
    (w/'admission_test.lsrk').write_text(''.join(out))
