import json
from vectors_build_record import events, cases


def compare(run,oracle,w):
    run.link(oracle/'record_cases.rs','record_cases',crates=('exact_session_host',))
    raw=run.run(w/'record_cases')
    assert (oracle/'records.jsonl').read_bytes()==raw.encode()
    src=(oracle/'adapter/why.rs').read_text()
    (w/'record_writer.rs').write_text(src[src.index('fn build_data('):src.index('fn receipt(')])
    source=(oracle/'record_cases.rs').read_text().replace('fn main()', 'fn samples()')
    source+=(oracle/'generated_records.rs').read_text()
    (w/'generated_records.rs').write_text(source)
    run.link(w/'generated_records.rs','generated_records','-L','.','-lstatic=manual')
    count,nested=map(int,run.run(w/'generated_records').split())
    assert count==1000000 and nested==62500
    run.report['record_cases']=dict(typed=len(list(cases(oracle))),generated=count,nested=nested)
    print('Build records',run.report['record_cases'],flush=True)


def wasm(oracle,w):
    docs=[]
    for doc in cases(oracle):
        rows=[[op,fields+['']*(3-len(fields)),flags,list(map(str,values+[0]*(4-len(values))))]
              for op,fields,flags,values in events(json.loads(doc))]
        docs.append([doc,rows])
    (w/'records.json').write_text(json.dumps(docs))
