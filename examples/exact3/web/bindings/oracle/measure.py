from pathlib import Path
import json,os,sys
from stage import work,rust,version_reference,member_reference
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
        ('member','Four membership regions covering When, Match and both indexed Each frame modes'),
        ('versions','Ordered version set and navigation insertion, four candidate lists including duplicates'),
        ('dom','DOM row template, four sheet and scan variants, owned output'),
        ('rollback','Rollback on four warm/cold UTF-8 success and missing/duplicate failure inputs, owned output')]:
        if name=='member':
            reference=member_reference().split('fn member_case(')[0]
        elif name=='versions':
            reference=version_reference()
        else:
            reference=helper+body('bindings.rs',name)
        (work/'reference.rs').write_text(reference)
        source=f'oracle/{name}-bench.rs' if name in ('member','versions') else 'oracle/bench.rs'
        driver=work/'driver'
        options=['--cfg','dom_trial'] if name=='dom' else []
        run('rustc','-O','--edition=2021',*options,source,'-L',work,'-lstatic=webbindings','-o',driver,
            env=dict(os.environ,ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),BINDINGS=str(work/'webbindings.rs')))
        benchmark(driver,evidence)
        path=Path('baseline.json')
        report=json.loads(path.read_text())
        report.update(workload=workload,sha256=evidence['rung1']['sha256'])
        if name!='rollback': path=Path(name+'-baseline.json')
        path.write_text(json.dumps(report,indent=2)+'\n')

def style_measure(run,evidence):
    for count in (4,32):
        driver=work/'style-driver'
        flags=['--cfg','many_styles'] if count==32 else []
        run('rustc','-O','--edition=2021',*flags,'oracle/style-bench.rs','-L',work,
            '-lstatic=webbindings','-o',driver,env=dict(os.environ,
            ADAPTER=str(Path('oracle/adapter/lib.rs').resolve()),BINDINGS=str(work/'webbindings.rs')))
        # bench writes baseline.json in its working directory.
        here=Path.cwd()
        try:
            os.chdir(work)
            benchmark(driver,evidence,f'{count} post-lowering CSS publications per node with owned state')
            report=json.loads(Path('baseline.json').read_text())
        finally:
            os.chdir(here)
        report.update(sha256=evidence['rung1']['sha256'])
        Path(f'style-{count}-baseline.json').write_text(json.dumps(report,indent=2)+'\n')
