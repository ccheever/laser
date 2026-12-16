"""Run the stock handler first. Replace the formatter controller only."""
from pathlib import Path
import json, os, shutil

def install(oracle,target):
    source=target.read_text()
    tests=source[source.index('#[cfg(test)]'):]
    target.write_text((oracle/'adapter/loan.rs').read_text()+'\n'+(oracle/'adapter/fmt.rs').read_text()+'\n'+tests)

def compare(run,oracle,w,capture=False):
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('    fn fix(')]+'}\n')
    shutil.copy(oracle/'cases.rs',w)
    shutil.copy(run.tree/'cli/src/ops/fmt.rs',w)
    run.link(w/'cases.rs','stockfmt',crates=('contract','contract_syntax'))
    stock=run.run(w/'stockfmt')
    if capture:(oracle/'fmt.jsonl').write_text(stock)
    assert stock.encode()==(oracle/'fmt.jsonl').read_bytes()
    assert len(stock.splitlines())==96
    print('Collected 96 stock outcomes',flush=True)
    install(oracle,w/'fmt.rs')
    flags=['--cfg','typed','-L','.','-lstatic=manual']
    run.link(w/'cases.rs','kfmt',*flags)
    actual=run.run(w/'kfmt')
    if stock!=actual:
        for i,(left,right) in enumerate(zip(stock.splitlines(),actual.splitlines())):
            if left!=right:raise AssertionError((i,left,right))
        raise AssertionError('different lengths')
    run.report['handlers']=len(actual.splitlines())
    print('All 96 typed outcomes matched',flush=True)
    shutil.copy(oracle/'spans.rs',w)
    run.link(w/'spans.rs','spans',*flags)
    n=int(run.run(w/'spans'))
    assert 0<n<1000000
    run.report['generated_spans']=dict(present=n,absent=1000000-n)
    print('Generated spans',run.report['generated_spans'],flush=True)
