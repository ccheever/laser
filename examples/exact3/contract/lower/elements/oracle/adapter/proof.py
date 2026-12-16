"""Instrument successful ABI calls and check consumption at the live entry."""
from pathlib import Path
import os,re
from .install import entries

def instrument(work):
    text=(work/'abi/elements.rs').read_text()
    for fn in re.findall(r'pub fn (cl_\w+)\(',text):
        start=text.index('pub fn '+fn+'(')
        pos=text.index('    Ok(',start)
        assert pos<text.index('\n}',start)
        trace=f'''
    static TRACED:std::sync::Once=std::sync::Once::new();
    TRACED.call_once(||{{
        if let Some(path)=std::env::var_os("ELEMENT_TRACE"){{
            use std::io::Write;
            std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
                .write_all(b"{fn}\\n").unwrap();
        }}
    }});
'''
        for entry,operation in entries.items():
            if operation==fn:
                trace+=f'    if std::env::var("ELEMENT_FLIP").as_deref()==Ok("{entry}"){{out_ret.positioned ^= 1;}}\n'
        text=text[:pos]+trace+text[pos:]
    (work/'instrumented.rs').write_text(text)

def compare(mode,work,crate,run):
    log=(work/(mode+'-contract-lower.log')).read_text()
    binary=Path(re.search(r'Running tests/attr_cuts.rs \(([^)]+)\)',log)[1])
    old=os.environ.copy()
    controls={}
    try:
        for entry,operation in entries.items():
            rows=[]
            for altered in (False,True):
                label=f'{mode}-{entry}-{int(altered)}'
                path=work/(label+'.tsv')
                trace=work/(label+'.trace')
                for file in (path,trace): file.unlink(missing_ok=True)
                os.environ.update(ELEMENT_CAPTURE=str(path),ELEMENT_FLIP=entry if altered else '',
                                  ELEMENT_BYPASS=entry if mode=='stock' else '',ELEMENT_TRACE=str(trace))
                log=run(label,binary,'--exact','a_lists_projection_is_its_list_style',cwd=crate)
                assert '1 passed' in log and operation in trace.read_text().splitlines()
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
