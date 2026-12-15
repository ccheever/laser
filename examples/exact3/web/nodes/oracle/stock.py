"""Link the pinned crate with an extra test module. Leave every original body intact."""
import os
from pathlib import Path
import shutil
import subprocess

def capture(work,root,run):
    dest=work/'stock'
    if not dest.exists():
        shutil.copytree(root,dest,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    src=dest/'web/src'
    target=work/'linked.tsv'
    target.unlink(missing_ok=True)
    projection=(root/'web/src/projection.rs').read_text()
    original=(root/'web/src/nodes_tests.rs').read_text()
    generators=original[original.index('fn prop_values'):original.index('fn cases()')]
    prelude="""
#[cfg(test)]
mod linked_nodes_oracle {
    use super::{escape, nodes, props};
    use exact_kernel_style::{NodeType,PropId,PropId as P,ControlKind};
    fn record(args:std::fmt::Arguments<'_>){
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var_os("WEB_NODES_VECTORS").unwrap()).unwrap();
        writeln!(f,"{args}").unwrap();
    }
    macro_rules! println { ($($t:tt)*)=>{record(format_args!($($t)*))} }
"""
    # Only the oracle module's call sites are changed. The crate's own
    # generators and attribute printer supply the inputs and answers.
    harness=Path('oracle/tables.rs').read_text().split('fn edges()')[0]
    harness=harness.replace('fn main()','#[test] fn harvest()').replace('    edges();','').replace('    urls();','')
    import re
    control=(root/'kernel/schema/src/control.rs').read_text()
    variants=re.findall(r'^    (\w+),',control,re.M)
    harness=harness.replace('ControlKind::ALL','['+','.join('ControlKind::'+v for v in variants)+']')
    start=harness.index('            let attribute =')
    end=harness.index('            println!("attr',start)
    harness=harness[:start]+'''
            let value=match ty {
                1=>exact_kernel_style::PropValue::Bool(raw.parse().unwrap()),
                2=>exact_kernel_style::PropValue::Int(raw.parse().unwrap()),
                _=>exact_kernel_style::PropValue::Str(raw.into()),
            };
            let attribute=props::attribute(id,&value,tag,if svg {nodes::SVG} else {nodes::HTML},
                &["target".into()]).unwrap();
''' + harness[end:]
    (src/'projection.rs').write_text(projection+prelude+generators+harness+'\n}\n')
    cmd=['cargo','test','--offline','--locked','--manifest-path',dest/'Cargo.toml','-p','exact-static-web',
         '--lib','--','--exact','projection::linked_nodes_oracle::harvest']
    log=run(*cmd,env=dict(os.environ,WEB_NODES_VECTORS=str(target)))
    assert '1 passed' in log
    actual=target.read_text().splitlines()
    expected=[x for x in Path('oracle/tables.tsv').read_text().splitlines() if not x.startswith(('edges\t','url\t'))]
    assert actual==expected and len(expected)==611
    return len(expected)
