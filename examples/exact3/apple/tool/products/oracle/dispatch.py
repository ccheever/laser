from pathlib import Path

def harvest(run, here):
    run(['rustc','--edition=2021',here/'oracle/entries.rs','-o','entries'])
    vectors=''
    for entry in range(10):
        flags=[0]
        if entry==8: flags=[0,16,32,48]
        if entry==9: flags=[i+16*(i%4)+256*((i//2)%4) for i in range(12)]
        for flag in flags:
            for answer in [0,1,2]:
                if entry in [4,5] and answer==1: continue
                name=['a/b','λ',''][answer]
                args=[str(entry),str(flag),str(answer),name]
                vectors+='\t'.join(args)+'\t'+run(['./entries',*args])
    return vectors

def tests(lit):
    source=Path('oracle/entries.lsrk').read_text()
    for i,line in enumerate(Path('oracle/entries.tsv').read_text().splitlines()):
        entry,flags,answer,name,options,app,path,want,output=line.split('\t')
        assert options==('0' if entry in ('4','5') else '7')
        response={'191':0,'0':1,'provider error':2}
        status=response.get(output,len(output.encode()))
        error='' if output in response else output
        source+=f"""
pub fn test_at_products_entry_{i}() -> bool:
	facets no_gc, fuel
	return at_products_entry_case(entry: {entry}, flags: {flags}, answer: {answer}, app: {lit(name.encode())}, expected_app: {lit(app.encode())}, expected_path: {lit(path.encode())}, want: {want}, result: {status}, error: {lit(error.encode())})
"""
    return source
