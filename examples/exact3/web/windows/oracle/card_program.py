from pathlib import Path
import os

def compare(run,work,stage):
    src=(Path(os.environ['RUST_TREE'])/'web/src/grouped.rs').read_text()
    target=work/'stock-runs.rs'
    start=src.index('const LOOK_PAST:')
    target.write_text(src[start:src.index('\n',start)]+'\n'+src[src.index('fn runs('):])
    os.environ.update(GROUPED_RUNS=str(target),BINDINGS=str(work/'windows.rs'))
    exe=work/'card-program'
    run('rustc','--edition=2021','-O','oracle/card_program.rs','-L',work,'-lstatic=windows','-o',exe)
    cases,refused=map(int,run(exe).split())
    stage['card_program']=dict(cases=cases,refused=refused)
