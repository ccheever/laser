from pathlib import Path
import os,sys
from stage import work,rust
sys.path.insert(0,'../oracle')
from bench import benchmark

def measure(run,evidence):
    # Both private Rust bodies are extracted verbatim from the pin.
    def body(file,decl):
        text=(rust/'web/src'/file).read_text()
        start=text.index('pub(crate) fn '+decl+'(')
        return text[start:text.index('\n}',start)+2]
    (work/'reference.rs').write_text('mod active { pub mod events {\n'+body('events.rs','replace_once')+'\n}}\n'+body('bindings.rs','rollback'))
    driver=work/'driver'
    run('rustc','-O','--edition=2021','oracle/bench.rs','-L',work,'-lstatic=webbindings','-o',driver,
        env=dict(os.environ,ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),BINDINGS=str(work/'webbindings.rs')))
    benchmark(driver,evidence)
    import json
    path=Path('baseline.json')
    report=json.loads(path.read_text())
    report['workload']='Rollback on four warm/cold UTF-8 success and missing/duplicate failure inputs, owned output'
    path.write_text(json.dumps(report,indent=2)+'\n')
