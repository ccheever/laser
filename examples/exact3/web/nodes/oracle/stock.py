"""Link the pinned crate with an extra test module. Leave every original body intact."""
import os
from pathlib import Path
import shutil
import subprocess

def capture(work,root,run):
    dest=work/'stock'
    if dest.exists(): shutil.rmtree(dest)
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
    use super::{nodes, props};
    use props::{href_url, media_url, image_url, href_url_for};
    use props::idref::IdText;
    use crate::sanitize;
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
    import tables
    section=tables.sections(root)
    arrays=section[section.index('const IMAGES:'):]
    ids=src/'idref.rs'
    ids.write_text(ids.read_text()+"""
#[cfg(test)]
impl IdText {
    pub(crate) fn oracle_edge(&self,name:&str)->bool { self.could_be(name) }
}
""")
    harness=Path('oracle/tables.rs').read_text()
    harness=harness.replace('fn main()','#[test] fn harvest()').replace('edges.could_be(', 'edges.oracle_edge(')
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
    (src/'projection.rs').write_text(projection+prelude+generators+arrays+harness+'\n}\n')
    cmd=['cargo','test','--offline','--locked','--manifest-path',dest/'Cargo.toml','-p','exact-static-web',
         '--lib','--','--exact','projection::linked_nodes_oracle::harvest']
    log=run(*cmd,env=dict(os.environ,WEB_NODES_VECTORS=str(target)))
    assert '1 passed' in log
    actual=target.read_text().splitlines()
    expected=Path('oracle/tables.tsv').read_text().splitlines()
    if actual!=expected:
        import difflib
        raise ValueError('\\n'.join(list(difflib.unified_diff(expected,actual))[:25]))
    assert len(expected)==1059
    return len(expected)
