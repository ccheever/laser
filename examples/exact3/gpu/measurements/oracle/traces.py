"""Drive the portable session with the same poll batches as device.rs."""
from pathlib import Path
from arms import assemble,replay
from vectors import literal

def vectors():
    # A reply carries submission, tag, index and the next pixel token.
    def reply(i,tag=0,index=0,token=0):
        return bytes([i,tag,index,token])
    commit=reply
    pixels=lambda i,n=0: reply(i,2,0,n)
    ready=lambda i: reply(1,3,i)
    good=b"".join(map(ready,reversed(range(24))))
    start=pixels(8,1)+reply(8,4)
    scripts={
      "block":[commit(1)+commit(9),commit(10)],
      "uncommitted":[commit(8)],"lost":[commit(9)+reply(9,5)],
      "drain":[commit(4)+pixels(9),pixels(4)],
      "first":[good,commit(1)],"again":[good,commit(1)*2],
      "wrong":[good,commit(2)],"duplicate":[good,ready(1)],
      "range":[good,ready(24)],"other":[good,pixels(1)],
      "read":[start,pixels(8,2)+commit(8)],"other submission":[start,commit(3)],
      "overflow":[start,pixels(8,2)+pixels(8,3)],"fault":[start,reply(8,1)],
    }
    for name in ["ok","black","red","green","short","wire"]:
        scripts[name]=[commit(1),pixels(1,1)]
    source=Path("oracle/scripted.lsrk").read_text()
    for i,row in enumerate(Path("oracle/device.tsv").read_text().splitlines()):
        name,success,submits,polls,_hash=row.partition("\t")[0].rsplit(" ",4)
        assert name==list(scripts)[i]
        batches=scripts[name]+[b""]
        source+=f'pub fn test_script_{i}() -> bool:\n\treturn gm_script(i: {i}, first: {literal(batches[0])}, last: {literal(batches[1])}, success: {success}, submits: {submits}, polls: {polls})\n'
    assert i+1==len(scripts)
    return source
def check(work,run):
    return replay(work/"traces.lsrk",assemble("fixture.order")+vectors(),run)
