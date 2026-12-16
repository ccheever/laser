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
    links=target.with_suffix('.links')
    links.unlink(missing_ok=True)
    extra=target.with_suffix('.early')
    extra.unlink(missing_ok=True)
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
    # Exercise the same link corpus through the actual module as well.
    corpus=Path('oracle/links.rs').read_text()
    init=corpus[corpus.index('    let mut corpus'):corpus.index('    let mode =')]
    init=init.replace('env!("WINDOW_TEST")','"../tests/multi_window_1212.rs"')
    emit=corpus[corpus.index('        for s in corpus'):corpus.index('        return;')]
    emit=emit.replace('println!(', 'writeln!(out,').replace('hex(&result));','hex(&result)).unwrap();')
    harness=harness.replace('    attributes();','    links();\n    attributes();')
    harness+="""
fn links(){
    use std::io::Write;
    use props::{exact_link_window,merge_noopener};
    let path=std::path::PathBuf::from(std::env::var_os("WEB_NODES_VECTORS").unwrap());
    let mut out=std::fs::File::create(path.with_extension("links")).unwrap();
"""+init+emit+'}\n'
    import early
    harness=harness.replace('    links();','    harvest_early();\n    links();')+early.harness(root)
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
    assert links.read_bytes()==Path('oracle/links.tsv').read_bytes()
    assert len(links.read_text().splitlines())==116
    assert extra.read_bytes()==Path('oracle/early.tsv').read_bytes()
    return len(expected)+116
