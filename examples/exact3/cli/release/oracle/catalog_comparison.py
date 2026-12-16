import json, shutil
from vectors_catalog_writer import inputs


def generated(run,oracle,w):
    src=(oracle/'adapter/update.rs').read_text()
    (w/'catalog_adapter.rs').write_text(src[src.index('fn catalog_result('):src.index('pub fn run(')])
    shutil.copy(oracle/'catalog_cases.rs',w)
    run.link(w/'catalog_cases.rs','generated_catalog','--cfg','typed','-L','.','-lstatic=manual')
    total=int(run.run(w/'generated_catalog'))
    assert total==1000000
    run.report['generated_catalog']=total
    print('Catalog publications',total,flush=True)


def wasm(oracle,w):
    cases=[]
    for i,(doc,text) in enumerate(map(json.loads,(oracle/'catalog.jsonl').read_text().splitlines())):
        parts=[[op,n,flag,present,fields,list(map(str,nums))]
               for op,n,flag,present,fields,nums in inputs(json.loads(doc))]
        cases.append([i+7,parts,doc,text])
    (w/'catalog.json').write_text(json.dumps(cases))
