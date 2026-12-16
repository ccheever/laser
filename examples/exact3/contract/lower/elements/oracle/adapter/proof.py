"""Instrument the generated ABI result on request in the test build."""
from pathlib import Path
import os,re,subprocess

entries={'prepare_element':'cl_element_step'}

def instrument(work):
    text=(work/'abi/elements.rs').read_text()
    for entry,fn in entries.items():
        start=text.index('pub fn '+fn+'(')
        pos=text.index('    Ok(out_ret)',start)
        assert pos<text.index('\n}',start)
        text=text[:pos]+f'''
    if let Some(path)=std::env::var_os("ELEMENT_TRACE"){{
        if !std::path::Path::new(&path).exists(){{std::fs::write(path,b"{fn}").unwrap();}}
    }}
    if std::env::var("ELEMENT_FLIP").as_deref()==Ok("{entry}"){{out_ret.positioned ^= 1;}}
''' +text[pos:]
    (work/'instrumented.rs').write_text(text)

def compare(mode,work,crate,run):
    log=(work/(mode+'-contract-lower.log')).read_text()
    binary=Path(re.search(r'Running tests/attr_cuts.rs \(([^)]+)\)',log)[1])
    old=os.environ.copy()
    controls={}
    try:
        for entry in entries:
            rows=[]
            for altered in (False,True):
                label=f'{mode}-{entry}-{int(altered)}'
                path=work/(label+'.tsv')
                path.unlink(missing_ok=True)
                os.environ.update(ELEMENT_CAPTURE=str(path),ELEMENT_FLIP=entry if altered else '')
                # Keep the original assertion in the test. The changed
                # field must be seen by the caller even on the first step.
                run(label,binary,'--exact','a_lists_projection_is_its_list_style',cwd=crate)
                rows.append(path.read_text().splitlines())
            assert rows[0] and rows[1]
            first=next(i for i,r in enumerate(rows[0]) if '\tok\t' in r)
            a,b=[r[first].split('\t') for r in rows]
            assert a[:2]==b[:2]
            controls[entry]=a[2]!=b[2]
    finally:
        os.environ.clear()
        os.environ.update(old)
    return controls
