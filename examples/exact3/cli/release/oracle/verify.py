from pathlib import Path
import shutil

def install(oracle,target):
    tests=target.read_text().split('#[cfg(test)]',1)[1]
    target.write_text((oracle/'adapter/verify.rs').read_text()+'\n#[cfg(test)]'+tests)

def compare(run,oracle,w,capture=False):
    parser=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(parser[parser.index('pub(crate) struct Reader'):parser.index('    fn fix(')]+'}\n')
    shutil.copy(oracle/'verify_cases.rs',w)
    outputs=[]
    for typed in (False,True):
        path=w/'verify.rs'
        shutil.copy(run.tree/'cli/src/ops/verify.rs',path)
        if typed:install(oracle,path)
        # Both unit-level probes take the same completion. Session I/O
        # is exercised separately by the unmodified Cargo tests.
        source=path.read_text()
        start=source.index('pub fn verify(')
        end=source.index('fn argv(' if typed else 'fn replay_argv(')
        tail=source[end:source.rindex('#[cfg(test)]')].replace('#[cfg(test)]','')
        commands='let mut next=Vec::new(); append_replays(value,&mut next); next' if typed else 'replays(value)'
        path.write_text(source[:start]+tail+'''
pub fn one(s:&str)->Option<Vec<String>>{ replay_argv(s) }
pub fn probe(value:&Value,_wait:bool)->Vec<exact_op::Next>{'''+commands+'}\n')
        name='kverify' if typed else 'stockverify'
        flags=['--cfg','typed','-L','.','-lstatic=manual'] if typed else []
        run.link(w/'verify_cases.rs',name,*flags,crates=('contract','exact_module_schema','exact_delivery','serde','exact_toolchain_api','exact_toolchain','exact_session_host','exact_session_api','exact_static_web','exact_session','exact_apple_stamp','tempfile','contract_syntax','exact_core_plan','exact_plan','exact_schema','exact_core_link','contract_lower','exact_macos'))
        outputs.append(run.run(w/name))
        print(name,len(outputs[-1].splitlines()),flush=True)
    stock,actual=outputs
    if stock!=actual:
        for i,(x,y) in enumerate(zip(stock.splitlines(),actual.splitlines())):
            if x!=y:raise AssertionError((i,x,y))
        raise AssertionError('different lengths')
    if capture:(oracle/'verify.jsonl').write_text(stock)
    assert stock.encode()==(oracle/'verify.jsonl').read_bytes()
    run.report['verify_cases']=len(stock.splitlines())

def generated(run,oracle,w):
    original=(run.tree/'cli/src/ops/verify.rs').read_text()
    (w/'original.rs').write_text(original[original.index('fn replay_argv('):original.index('#[cfg(test)]')])
    shutil.copy(oracle/'generated_verify.rs',w)
    run.link(w/'generated_verify.rs','generated_verify','--cfg','typed','-L','.','-lstatic=manual')
    total,accepted,documents=map(int,run.run(w/'generated_verify').split())
    assert total==1000000 and documents==32259 and 0<accepted<total
    run.report['generated_verify']=dict(total=total,accepted=accepted,documents=documents)
    print(run.report['generated_verify'],flush=True)
