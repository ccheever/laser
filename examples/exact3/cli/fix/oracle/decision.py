import json
from replay import lit

def replay(oracle):
    out=[(oracle/'decision.lsrk').read_text()]
    cases=json.loads((oracle/'decisions.json').read_text())
    for i,(g,b,dry,kind,links,error,tag,reason,value,count,after) in enumerate(cases):
        out.append(f"""pub fn test_xcli_decision_{i}() -> bool:
	facets fuel
	return xcli_f_decision(g: {lit(bytes(g))}, bytes: {lit(bytes(b))}, dry: {str(dry).lower()}, kind: {kind}, links: {links}, error: {error}, tag: {tag}, reason: {reason}, value: {lit(value.encode())}, count: {count}, after: {lit(bytes(after))})""")
    return '\n'.join(out)+'\n'

def check_files(run,oracle,w,source):
    import shutil
    shutil.copy(source/'file.rs',w/'original_file.rs')
    shutil.copy(oracle/'adapter/file.rs',w/'file_host.rs')
    shutil.copy(oracle/'adapter/edit.rs',w)
    shutil.copy(oracle/'decide.rs',w)
    for name,flags in [('stockdecide',[]),('kdecide',['--cfg','typed','-L','.','-lstatic=manual'])]:
        run.link(w/'decide.rs',name,*flags)
        text=run.run(w/name)
        assert text.encode()==(oracle/'decisions.json').read_bytes(),name
        run.report[name]=len(json.loads(text))
    print('Compared',run.report['kdecide'],'decisions',flush=True)

def mutations(run,body,tests):
    from pathlib import Path
    source=Path('fix/file.lsrk').read_text().rstrip()
    assert body.count(source)==1
    seeds=[
        ('regular','if kind!=0:', 'if kind==0:',2),
        ('links','unix and links>1','unix and links>2',4),
        ('missing','b"there is no file at this path"', 'b"missing"',5),
        ('stale plan','if tag==83:', 'if tag==84:',12),
        ('range text','b" is outside 0.."', 'b" outside 0.."',14),
        ('overlap','b" overlap"', 'b" overlaps"',9),
        ('order','b"; "', 'b", "',10),
        ('edit offsets','i: r.i+8','i: r.i',6),
        ('all edit groups','link=file+8','link=8',7),
        ('dry finish','if dry: state[0]=4','if not dry: state[0]=4',27),
        ('written','plan.read_u32_le(155)','plan.read_u32_le(154)',6),
        ('revision','s: plan.tail(84)','s: plan.tail(9)',15),
    ]
    split=tests.split('pub fn test_xcli_decision_')
    labels=[]
    for label,before,after,index in seeds:
        assert source.count(before)==1,before
        fault=body.replace(source,source.replace(before,after))
        test=split[0]+'pub fn test_xcli_decision_'+split[index+1]
        assert run.replay(fault,test,True)['failed']==1
        labels.append(label)
        print('Refused',label,flush=True)
    return labels
