"""Specific semantic faults beyond the per-file kmutate sample."""
from pathlib import Path
import json,os,subprocess,re
# Each left side occurs exactly once in the joined translation unit.
faults=[
    ("reach line",'var site=cs_norm_get(a:, x: attr, i: 2)\n      if cs_norm_get(a:, x: site, i: 0)==0','var site=cs_norm_get(a:, x: attr, i: 2)\n      if cs_norm_get(a:, x: site, i: 1)==0'),
    ("columns line",'var site=cs_norm_get(a:, x: columns, i: 2)\n      if cs_norm_get(a:, x: site, i: 0)==0','var site=cs_norm_get(a:, x: columns, i: 2)\n      if cs_norm_get(a:, x: site, i: 1)==0'),
    ("last empty","x: dest)==0 or idx==6:","x: dest)==0:"),
    ("grid maximum","1..<65:","1..<64:"),
    ("grid zero sentinel","1..<65:","0..<65:"),
    ("grid minimum","1..<65:","2..<65:"),
    ("cached inheritance depth","if depth>64:","if depth>=64:"),
    ("active inheritance depth","x: path)>=64:","x: path)>=63:"),
    ("motion shape",'b"@ExactRM"','b"@ExactRM2"'),
    ("bind action",'b"@__bind_"','b"@__bind2_"'),
    ("gate reuse","xs: derives, name:, reverse: false)==0:","xs: derives, name:, reverse: false)!=0:"),
    ("fragment fill","if op==2 and cs_norm_tag(a:, x: node)==2:","if op==2 and cs_norm_tag(a:, x: node)==7:"),
]
if __name__=="__main__":
    src=Path("norm.lsrk").read_text()+Path("limits.lsrk").read_text()
    here=Path.cwd()
    out=here/'fault'
    out.mkdir(exist_ok=True)
    results={}
    for name,before,after in [("control",None,None),*faults]:
        if before:assert src.count(before)==1,(name,src.count(before))
        (out/'norm.lsrk').write_text(src if not before else src.replace(before,after))
        subprocess.run([os.environ['LASER'],'build','norm.lsrk','--dev','--lean','--force-all-checks',
                        '--emit-abi','abi','--static-lib','libnorm.a'],cwd=out,check=True,stdout=(out/'build.log').open('w'))
        subprocess.run(['cc','-I.','-ffp-contract=off',Path(__file__).with_name('replay.c').resolve(),
                        'libnorm.a','-lm','-o','replay'],cwd=out,check=True)
        result=subprocess.run(['./replay',here/'loans.bin'],cwd=out,text=True,capture_output=True,timeout=90)
        if not before:
            assert result.returncode==0,result
            continue
        if name=="grid zero sentinel":
            # 0 is also the invalid count sentinel, so this is a second
            # control. Its equivalent behavior is in mutation-survivors.tsv.
            assert result.returncode==0,result
            results[name]=None
            continue
        m=re.fullmatch(r'mismatch (\d+)\n',result.stderr)
        assert result.returncode==1 and m,(name,result)
        results[name]=int(m[1])
        print(name,"refused at case",results[name],flush=True)
    Path('boundaries.json').write_text(json.dumps(results))
