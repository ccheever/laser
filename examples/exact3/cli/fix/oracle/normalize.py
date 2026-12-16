"""Compare the compatibility reader with serde on valid JSON arrays."""
from pathlib import Path
import json,shutil,sys

def compare(run,oracle,w):
    shutil.copy(oracle/'normalize.rs',w)
    run.link(w/'normalize.rs','normalize','-L','.','-lstatic=manual')
    inputs=run.run(sys.executable,'-B',oracle/'normalize_cases.py')
    answers=run.run(w/'normalize',stdin=inputs).splitlines(True)
    vectors=(oracle/'normalize.jsonl').read_text().splitlines(True)
    assert len(answers)==len(inputs.splitlines())==1334
    assert len(vectors)==29 and answers[:len(vectors)]==vectors
    for index,src,ordinal,message in edges(oracle):
        assert json.loads(answers[index])==[src,ordinal,message]
    run.report["normalization_edges"]=len(edges(oracle))
    run.report['normalized']=len(answers)
    print('Compared compatibility records',len(answers),flush=True)

def edges(oracle):
    data=(oracle/'normalize_edges.jsonl').read_text().splitlines()
    return [json.loads(line) for line in data]

def vectors(oracle):
    from decoder import encode
    for line in (oracle/'normalize.jsonl').read_text().splitlines():
        src,index,result=json.loads(line)
        expected=encode(20,result) if index==4294967295 else result.encode()
        yield src.encode(),index,expected

    for _,src,ordinal,message in edges(oracle):
        yield src.encode(),ordinal,message.encode()

def replay(oracle):
    from replay import lit
    lines=[(oracle/'normalize.lsrk').read_text()]
    for i,(src,index,data) in enumerate(vectors(oracle)):
        lines.append(f"""pub fn test_xcli_normalize_{i}() -> bool:
	facets fuel
	return xcli_normal_test(src: {lit(src)}, ordinal: {index}, expected: {lit(data)})""")
    return '\n'.join(lines)+'\n'

def wasm(oracle,w):
    rows=[[list(src),ordinal,list(result)] for src,ordinal,result in vectors(oracle)]
    (w/'normalize.json').write_text(json.dumps(rows))

def mutations(run,body,tests):
    from batch import refuse
    cases=[
        ('last key','take(t[best+3]))<=0','take(t[best+3]))<0',2),
        ('root ordinal','index=count','index=0',3),
        ('positional command','code=18+which','code=18',14),
        ('missing kind','field \\x60kind','field \\x60Kind',16),
        ('enum object','if key!=a and','if key==a and',9),
        ('record count','count: fields,edit dst:','count: fields+1,edit dst:',27),
    ]
    # Provide the decoder assertion to every mutant, without duplicating
    # the unchanged production decoder in the combined K source.
    helper=Path('fix/oracle/decode.lsrk').read_text()
    return refuse(run,body,helper+'\n'+tests,['normalize'],
                  [(name,before,after,'normalize_'+str(i)) for name,before,after,i in cases],6)
