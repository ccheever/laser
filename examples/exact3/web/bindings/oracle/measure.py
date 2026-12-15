from pathlib import Path
import json,os,sys
from stage import work,rust,version_reference
sys.path.insert(0,'../oracle')
from bench import benchmark

def measure(run,evidence):
    # Both private Rust bodies are extracted verbatim from the pin.
    def body(file,decl):
        text=(rust/'web/src'/file).read_text()
        start=text.index('pub(crate) fn '+decl+'(')
        return text[start:text.index('\n}',start)+2]
    helper='mod active { pub mod events {\n'+body('events.rs','replace_once')+'\n}}\n'
    rows=[row for row in json.loads(Path('oracle/vectors.json').read_text()) if row[0]==12 and 'Ok' in row[3]]
    assert [row[1] for row in rows]==list(range(4))
    data=[]
    for _,flags,source,_,pins,placement in rows:
        fields=[]
        for key,text in [('source',source),('pins',pins),('placement',placement)]:
            file=f'{key}{flags}.txt'
            (work/file).write_text(text)
            fields.append(f'include_str!("{file}")')
        data.append(f'({fields[0]}, {flags}u32, {fields[1]}, {fields[2]})')
    (work/'dom_inputs.rs').write_text('['+',\n'.join(data)+']')
    for name,workload in [
        ('versions','Ordered version set and navigation insertion, four candidate lists including duplicates'),
        ('dom','DOM row template, four sheet and scan variants, owned output'),
        ('rollback','Rollback on four warm/cold UTF-8 success and missing/duplicate failure inputs, owned output')]:
        version=name=='versions'
        (work/'reference.rs').write_text(version_reference() if version else helper+body('bindings.rs',name))
        driver=work/'driver'
        options=['--cfg','dom_trial'] if name=='dom' else []
        run('rustc','-O','--edition=2021',*options,'oracle/versions-bench.rs' if version else 'oracle/bench.rs','-L',work,'-lstatic=webbindings','-o',driver,
            env=dict(os.environ,ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),BINDINGS=str(work/'webbindings.rs')))
        benchmark(driver,evidence)
        path=Path('baseline.json')
        report=json.loads(path.read_text())
        report.update(workload=workload,sha256=evidence['rung1']['sha256'])
        if name!='rollback': path=Path(name+'-baseline.json')
        path.write_text(json.dumps(report,indent=2)+'\n')
