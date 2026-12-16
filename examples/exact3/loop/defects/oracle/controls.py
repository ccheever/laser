"""Instrument the disposable generated bindings, independently of adapter code."""
from pathlib import Path
from collections import Counter
import re

def entries(dst):
    source=(dst/'loop/src/defects.rs').read_text()
    names=set(re.findall(r'ffi::lo_defects_(\w+)\(',source))
    assert names and names==set(re.findall(r'bypass\("(\w+)"\)',source))
    return names

def instrument(folder,dst):
    abi=folder/'abi/defects.rs'
    code=abi.read_text()
    visited=set()
    # Corrupt only after the actual K call. A Rust body which ignores its
    # successful answer would still pass the original case under this fault.
    def wrap(match):
        name=match[2]
        if name not in entries(dst): return match[0]
        visited.add(name)
        corrupt={'active':'!out_ret','capture':'{words[0]=1; words[3]=0; out_ret}',
                 'emit':'{dst.fill(0); out_ret}','decode':'-1','misshapen':'1',
                 'select':'0','candidate':'{index[0]=u32::MAX; out_ret}',
                 'io':'{dst.fill(0); out_ret}','prefix':'{dst.fill(0); out_ret}',
                 'path':'{dst.fill(0); out_ret}','literal':'{dst.fill(0); out_ret}',
                 'shape':'{ends[0]=0; out_ret}','build':'1','step':'0','allowance':'0','judge':'4'}.get(name,'out_ret ^ 1')
        return match[1]+f'''
    if let Some(path)=std::env::var_os("LO_DEFECTS_TRACE") {{
        use std::io::Write;
        std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap()
            .write_all(b"{name}\\n").unwrap();
    }}
    if std::env::var("LO_DEFECTS_CORRUPT").as_deref()==Ok("{name}") {{
        return Ok({corrupt});
    }}
    Ok(out_ret)'''
    code=re.sub(r'(pub fn lo_defects_(\w+)\([^\n]*\n[^}]*?(?:.*?LaserError::from_status\(st\)\?;))\s*Ok\(out_ret\)',wrap,code,flags=re.S)
    assert visited==entries(dst),visited^entries(dst)
    path=folder/'traced.rs'
    path.write_text(code)
    return path

def trace(dst,path):
    counts=Counter(path.read_text().splitlines()) if path.exists() else Counter()
    assert set(counts)==entries(dst),set(counts)^entries(dst)
    return dict(sorted(counts.items()))

def verify(work, dst, data):
    hits=trace(dst,work/'adapter.calls')
    # The unmodified, matching stock suite provides every Rust-only
    # replacement. Require a completed K call for each adapter operation
    # independently of the test verdicts.
    stock=work/'stock.calls'
    stock_counts=Counter(stock.read_text().splitlines()) if stock.exists() else Counter()
    assert data['stock']==data['adapter']
    denied=[]
    for name in sorted(hits):
        replacement={**hits,name:stock_counts[name]}
        if not all(replacement.values()):
            denied.append(name)
    assert set(denied)==entries(dst)==set(data['bypasses'])==set(data['corruptions'])
    return dict(completed=hits,stock_replacements_rejected=denied,
                command='LO_DEFECTS_TRACE=adapter.calls cargo test (same original cases as stock)')
