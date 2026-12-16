"""Check the state transitions independently of the full web application."""
from pathlib import Path
import os,shutil

def compare(work,run,n):
    source=(Path(os.environ['RUST_TREE'])/'web/src/shapes.rs').read_text()
    i=source.index('    fn function(&self, action:')
    j=source.index('    pub fn action(',i)
    runtime=source[source.index('    pub fn runtime('):source.index('    pub fn selected(')]
    sanitize=(Path(os.environ['RUST_TREE'])/'web/src/sanitize.rs').read_text()
    start=sanitize.index('pub fn escape_inline_script(')
    sanitizer=sanitize[start:sanitize.index('\n}',start)+2]
    (work/'stock-index.rs').write_text('mod sanitize {\n'+sanitizer+'}\nimpl Shapes {\n'+source[i:j]+runtime+'}\n')
    start=source.index('fn in_list(')
    (work/'stock-list.rs').write_text(source[start:source.index('\n}',start)+2])
    shutil.copy('oracle/adapter/ancestry.rs',work/'list-facts.rs')
    shutil.copy('oracle/ancestry.rs',work)
    linked=Path('oracle/adapter/intern.rs').read_text().replace('crate::shapes_bridge::observed_emit','bridge::emit')
    (work/'current.rs').write_text('#[derive(Default)] struct Current {bodies:RefCell<String>}\n'
        +'impl Current {fn function(&self, action: Option<exact_plan::ActionsId>, body: String)->String {'
        +linked+'}}\n')
    shutil.copy('oracle/index-bench.rs',work)
    shutil.copy('oracle/document-index.rs',work)
    shutil.copy('oracle/piece.rs',work)
    shutil.copy('oracle/index.rs',work)
    shutil.copy('oracle/adapter/bridge.rs',work)
    run('rustc','--edition=2021','-O',work/'index.rs','-L',work,'-lstatic=shapes','-o',work/'index',
        env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
    rows=run(work/'index','0')
    completed=int(run(work/'index',str(n)))
    assert completed==n,(completed,n)
    return rows
