from pathlib import Path
import json,shutil
from replay import lit

def replay(oracle):
    lines=[]
    for i,(kind,s,path,present,line,col,answer) in enumerate(json.loads((oracle/'panic.json').read_text())):
        arg=lit(s.encode())
        if kind==4:
            expr=f'xcli_public_location(file: {arg},edit dst: d.as_mut_slice())'
        else:
            expr=f'xcli_process_record(kind: {kind},message: {arg},place: {lit(path.encode())},present: {str(present).lower()},line: {line},column: {col},edit dst: d.as_mut_slice())'
        lines.append(f"""pub fn test_xcli_record_{i}() -> bool:
	facets fuel
	var d: FixedArray[u8,512]=fixed_new()
	let n={expr}
	return n=={len(answer)} and d.as_slice().eq_at(0,{lit(bytes(answer))})""")
    return '\n'.join(lines)+'\n'

def compare(run,oracle,w):
    src=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(src[src.index('pub(crate) struct Reader'):src.index('    fn fix(')]+'}\n')
    shutil.copy(oracle/'panic_cases.rs',w)
    shutil.copy(oracle/'adapter/panic.rs',w)
    run.link(w/'panic_cases.rs','records','-L','.','-lstatic=manual')
    assert run.run(w/'records').encode()==(oracle/'panic.json').read_bytes()
    for kind in ['owned','opaque','borrowed']:
        run.run(w/'records',kind)
    run.report.update(location_paths=100000,hooks=3,record_vectors=25)

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('last src','choice=previous\n\t\t\t\tseen','choice=0\n\t\t\t\tseen',1),
        ('root separator','separator=true\n\twhile','separator=false\n\twhile',5),
        ('relative path','file[0]!=47','file[0]==47',10),
        ('opaque payload','a panic without a message','a panic without message',21),
        ('line and column','bits: as_u64(column)','bits: as_u64(line)',18),
        ('output remedy','Free the space','Free space',23),
        ('panic command','b"--json"','b"-json"',15),
    ]
    return refuse(run,body,tests,['panic'],[(a,b,c,'record_'+str(i)) for a,b,c,i in seeds],7,'process')
