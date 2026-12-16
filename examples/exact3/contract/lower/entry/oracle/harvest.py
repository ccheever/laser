"""Instrument copies of the three stock integration binaries for capture only."""
import os,re,shutil,hashlib
from pathlib import Path
here=Path(__file__).parent
files=['attr_cuts','llp1245_regressions','llp1254_001_data_and_svg']

def harvest(work,root,run,label):
    tests=root/'contract/lower/tests'
    out=work/(label+'.tsv')
    shutil.copyfile(here/'harvest.rs',tests/'support/harvest.rs')
    args=[]
    for name in files:
        args+=['--test','capture_'+name]
        text=(tests/(name+'.rs')).read_text()
        if name=='attr_cuts':
            shutil.copytree(tests/name,tests/'capture_attr_cuts')
            text=text.replace('path = "attr_cuts/','path = "capture_attr_cuts/')
        (tests/('capture_'+name+'.rs')).write_text(text+'\n#[path="support/harvest.rs"] mod harvest;\n')
    for f in [*(tests/('capture_'+name+'.rs') for name in files),*(tests/'capture_attr_cuts').glob('*.rs')]:
        text=f.read_text().replace('contract_lower::lower_all','crate::harvest::lower_all')
        text=text.replace('let result = lower_at_tier(', 'let result = crate::harvest::lower_at_tier(')
        text=re.sub(r'contract_syntax::parse\((&?\w+)\)',r'contract_syntax::parse(crate::harvest::input(\1))',text)
        text=text.replace('if let Some(text) = design {','if let Some(text) = design { crate::harvest::input(text);')
        if f.name=='press.rs':
            text=text.replace('attrs.insert(at, again.clone());','attrs.insert(at, again.clone()); crate::harvest::input(&format!("insert {at} {again:?}"));')
        f.write_text(text)
    os.environ['ENTRY_HARVEST']=str(out)
    result=run('cargo','test','--offline','--locked','-p','contract-lower',*args,'--','--test-threads=1',cwd=root)
    count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',result)))
    assert count>0
    rows=out.read_text().splitlines()
    assert len(set(s.split('\t')[0] for s in rows))==count
    return dict(cases=count,inputs=sum('\tinput\t' in s for s in rows),
                results=sum('\tinput\t' not in s for s in rows),
                sha256=hashlib.sha256(out.read_bytes()).hexdigest())
