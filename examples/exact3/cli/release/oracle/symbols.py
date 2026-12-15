import shutil

def contents(oracle):
    packet=(oracle.parent/'vendor/evolution/fault_packet.rs').read_text()
    return ('#[allow(unused_variables)]\nmod symbol_packet {\n'+packet+
            '\n}\n'+(oracle/'adapter/symbols.rs').read_text())

def install(oracle,target):
    s=target.read_text()
    a=s.index('pub fn symbolicate(')
    b=s.index('/// '+chr(96)+'exact migrate',a)
    target.write_text(s[:a]+contents(oracle)+'\n'+s[b:])

def compare(run,oracle,w,capture=False):
    (w/'symbols.rs').write_text(contents(oracle))
    shutil.copy(oracle/'symbol_cases.rs',w)
    run.link(w/'symbol_cases.rs','symbol_cases','-L','.','-lstatic=manual',crates=('exact_delivery',))
    result=run.run(w/'symbol_cases')
    if capture:(oracle/'symbols.jsonl').write_text(result)
    assert (oracle/'symbols.jsonl').read_bytes()==result.encode()
    run.report['symbol_cases']=len(result.splitlines())
    print('Symbolicate',run.report['symbol_cases'],flush=True)
    total,successes,refusals=map(int,run.run(w/'symbol_cases','generated').split())
    assert total==1000000 and 0<successes<total and successes+refusals==total
    run.report['generated_symbols']=dict(cases=total,successes=successes,refusals=refusals)
    print(run.report['generated_symbols'],flush=True)
