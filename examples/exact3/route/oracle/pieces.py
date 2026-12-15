"""Plan an exhaustive replay. Expected wire bytes always originate in Rust."""
import json
import struct
import subprocess
from pathlib import Path

from compare import S, native, heap
from replay import encode


def rust(q):
    src=json.dumps(q, ensure_ascii=False, separators=(",", ":")).encode()
    answer=subprocess.check_output([S/"reference"],input=src+b"\n")
    return src,encode(answer)


def chunks(q, expected):
    # Each of the two literal patterns and all three lookups has the
    # identical prefix. Split only on complete segment boundaries. Every
    # piece keeps the root and both disambiguating terminal edges.
    rows=q["table"]["routes"]
    prefix=rows[1]["pattern"].removesuffix("/one")
    assert rows[2]["pattern"]==prefix+"/two"
    paths=[r["pattern"] for r in rows[1:]]
    if q["op"]=="indices":
        assert q["arg"]==paths+[prefix]
    segments=prefix.split("/")[1:]
    assert len(segments)==4096 and set(segments)=={"segment"}
    parts=["/"+"/".join(segments[j:j+8]) for j in range(0,len(segments),8)]
    assert "".join(parts)==prefix

    def shard(p):
        sub=[p+"/one",p+"/two"]
        small=dict(q,table=dict(routes=[rows[0],dict(rows[1],pattern=sub[0]),
                                       dict(rows[2],pattern=sub[1])]))
        if "arg" in q:
            small["arg"]=sub+[p]
        return rust(small)

    # Account for the repeated fixed work (root, two terminal edges and
    # three lookups) once. Ask Rust for the cost with no shared prefix.
    indexing=q["op"]=="indices"
    if indexing:
        zero=json.loads(shard("")[1])["visits"]
        total=zero
    answers={p:shard(p) for p in set(parts)}
    for part in parts:
        src,raw=answers[part]
        found=json.loads(raw)
        if indexing:
            assert found["indices"]==expected["indices"] and found["fallback"]==expected["fallback"]
            total+=found["visits"]-zero
        else:
            assert found==expected is None
        yield src,raw
    if indexing:
        assert total==expected["visits"]


def plan(i,src,ref):
    if i in (2108,2109):
        yield from chunks(json.loads(src),json.loads(ref))
    elif i in (167,5252):
        # One nonempty value byte retains the query, escapes and fragment.
        q=json.loads(src)
        assert q["op"] in ("protocol","search") and q["arg"].count("x"*16384)==1
        q["arg"]=q["arg"].replace("x"*16384,"x")
        short=rust(q)
        assert json.loads(short[1])==json.loads(ref).replace("x"*16384,"x")
        yield short
    else:
        yield src.encode(),encode(ref)


with (S/"pilot.bin").open("wb") as pilot, (S/"pieces.bin").open("wb") as extra:
    counts=[]
    sizes=json.loads((S/"words.json").read_text())
    for i,line in enumerate((S/"vectors.jsonl").read_text().splitlines()):
        jobs=list(plan(i,*json.loads(line)))
        assert jobs
        counts.append(len(jobs))
        for part,(src,want) in enumerate(jobs):
            words=sizes[i]
            if i in (167,2108,2109,5252):
                assert native(src)==want
                words=heap[4]
                extra.write(struct.pack("<II",len(src),len(want))+src+want)
            pilot.write(struct.pack("<IIIII",i,part,words,len(src),len(want))+src+want)
assert len(counts)==len(sizes)
(S/"parts.json").write_text(json.dumps(counts))
print(len(counts),"vectors scheduled in",sum(counts),"Pilot calls")
