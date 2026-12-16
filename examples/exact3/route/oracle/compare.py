import struct
import ctypes as ct
import json
import os
import random
import subprocess
from pathlib import Path

S = Path(os.environ["S"])
C = json.loads((Path(os.environ["R"]) / "route/tests/corpus.json").read_text())
rng = random.Random(1038)
cases = []
missing = object()


def case(q, expected=missing):
    cases.append((q, expected))


def urls():
    for field, op in zip(("canonical", "location_of", "fragments", "components", "search"),
                         ("canonical", "location", "fragment", "component", "search")):
        for row in C[field]:
            case(dict(op=op, arg=row.get("input", row.get("url")), name=row.get("name", "")), row["expected"])
            if op == "canonical":
                case(dict(op=op, arg=row["expected"]), row["expected"])
    for a in ["%FF", "%E0%A0", "%F4%90%80%80", "%00", "🍊", "a+b", "%ef%bf%bd"]:
        case(dict(op="fragment_id", arg=a))
        case(dict(op="search", arg="/?a="+a, name="a"))
    name = "exactreprox05"
    for protocol, template in [(name, "/open?u=%s"), (name.upper(), "/open?u=%s"),
                               ("other", "/open?u=%s"), (name, "/open"), (name, "//%s"),
                               (name, "/%s#"), (name, "/%s%s")]:
        case(dict(op="protocol", arg=name+"://auth/x?request=1#frag", name=protocol, template=template))
    long = name+"://auth/x?request="+"x"*16384+"#frag"
    case(dict(op="protocol", arg=long, name=name, template="/open?u=%s"))
    for _ in range(250):
        a = rng.choice(["https://x", "sc://", "x:/", "", "/?a=", "/#"])
        a += "".join(rng.choices("aA0:;=?#&+%2e./\\ \r\t\n\x00é🕊|'\x60{}", k=rng.randrange(64)))
        for op in ("canonical", "location", "fragment", "component", "fragment_id", "search"):
            case(dict(op=op, arg=a, name="a"))
    case(dict(op="params_map", arg={"z":"last", "a":"first", "🙂":"ok", "":"empty"}))


class Loan(ct.Structure):
    _fields_ = [("ptr", ct.c_void_p), ("length", ct.c_uint32)]


if not os.getenv("HARVEST_ONLY"):
    run = ct.CDLL(str(S/"route.dylib")).laser_route_run
    run.argtypes = [Loan, Loan, Loan, ct.POINTER(ct.c_uint32)]
dst = ct.create_string_buffer(2**21)
heap = (ct.c_uint32 * 2**23)()


def native(src, capacity=len(heap), limit=len(dst)):
    buf = ct.create_string_buffer(src)
    n = ct.c_uint32()
    status = run(Loan(ct.addressof(buf), len(src)), Loan(ct.addressof(dst), limit),
                 Loan(ct.addressof(heap), capacity), ct.byref(n))
    assert status == 0, (status, src[:300])
    return dst[:n.value]


def compare():
    requests = [json.dumps(q, ensure_ascii=i>=5315, separators=(",", ":")).encode() for i,(q, _) in enumerate(cases)]
    answers = subprocess.run([S/"reference"], input=b"\n".join(requests)+b"\n",
                             capture_output=True, check=True).stdout.splitlines()
    assert len(answers) == len(cases)
    with (S/"vectors.jsonl").open("w") as vectors:
        for src,ref in zip(requests,answers):
            vectors.write(json.dumps([src.decode(),ref.decode()])+"\n")
    if os.getenv("HARVEST_ONLY"):
        print(len(cases), "Rust vectors recorded")
        return
    from replay import encode
    sizes=[]
    with (S/"pairs.jsonl").open("w") as pairs, (S/"replay.bin").open("wb") as binary:
        for i, ((q, fixture), src, ref) in enumerate(zip(cases, requests, answers)):
            raw = native(src)
            assert raw, (i, src[:200], heap[4:6])
            k = json.loads(raw)
            rust = json.loads(ref)
            if fixture is not missing:
                assert rust == fixture, (i, q, rust, fixture)
            if k != rust:
                print("disagreement", i, str(q)[:600], str(k)[:600], str(rust)[:600])
                (S/"diff.json").write_text(json.dumps([q,k,rust],indent=2))
                raise AssertionError(i)
            sizes.append(heap[4])
            expected = encode(ref)
            assert expected == raw, (i,raw[:300],expected[:300])
            binary.write(struct.pack("<II",len(src),len(expected))+src+expected)
            pairs.write(json.dumps([src.decode(),expected.decode()])+"\n")
    (S/"words.json").write_text(json.dumps(sizes))
    print(len(cases), "native differential requests passed")
    for bad in [b'{"arg":"\xff"}', b'{"op":}', b'{"x":"\\ud800"}', b'{"x":18446744073709551616}']:
        assert not native(bad)
    assert not native(requests[0],capacity=17)
    assert not native(requests[0],limit=1)
    assert json.loads(native(requests[0])) == json.loads(answers[0])
    # The request object counts toward serde_json's recursion limit.
    for depth in (126,127,128,129):
        src=b'{"op":"canonical","arg":"/a","x":'+b'['*(depth-1)+b']'*(depth-1)+b'}'
        raw=native(src)
        assert raw==(b'"/a"' if depth<128 else b""), (depth,raw)
    print("invalid input, resource refusal and retry passed")


if __name__ == "__main__":
    urls()
    from tables import tables
    tables(C,case,rng)
    from navigation import navigation
    navigation(C,case,rng)
    from projection import projection
    projection(S,case,rng)
    from navigation import step
    from tables import row
    for q,_ in cases.copy():
        if q["op"]=="indices" and any(r["name"]=="article" for r in q["table"]["routes"]):
            for a in q["arg"]:
                case(dict(op="run",table=q["table"],steps=[step("launch",a)]))
    case(dict(op="run",table=C["tables"]["interview"],steps=[
        step("launch_rooted","/prompt/7/write#draft"),step("push","/people/ann"),
        step("select","home"),step("select","prompts")]))
    case(dict(op="check",table=dict(routes=[row("home","/",2**32-1)])))
    for key in ["a","b","z","zz"]:
        case(dict(op="insert",arg=["a","left","z","right"],name=key,value="new"))
    long = "exactreprox05://auth/x?request="+"x"*16384+"#frag"
    case(dict(op="search",arg="/open?u=exactreprox05%3A%2F%2Fauth%2Fx%3Frequest%3D"+"x"*16384+"%23frag",name="u"),long)
    # Replay operations that branch from an intermediate result in the Rust tests.
    for q,_ in cases.copy():
        if q["op"]!="run" or "router" in q or not q["steps"]:
            continue
        first=q["steps"][0]
        if first["arg"]=="/notes/1" and first["verb"]=="launch_rooted":
            case(dict(op="run",table=q["table"],steps=[first,step("replace_entity","/compose",queries=[])]))
        if first["arg"] in ["/item/new/edit?draft=1","/item/7/edit"] and q.get("checked"):
            line=json.dumps(q).encode()+b"\n"
            state=json.loads(subprocess.check_output([S/"reference"],input=line))[0][0]
            case(dict(op="validate",table=q["table"],router=state),None)
    for q,_ in cases.copy():
        if q["op"]=="project" and q.get("x")==200:
            case(dict(q,x=0,w=0))
    messages=C["tables"]["messages"]
    launch=dict(op="run",table=messages,steps=[step("launch","/")])
    case(launch)
    r=json.loads(subprocess.check_output([S/"reference"],input=json.dumps(launch).encode()+b"\n"))[0][0]
    for n in [2**53-1,2**53-2]:
        for verb in ("push","open","go","replace"):
            arg="/?draft=1" if verb=="replace" else "/t/5/details"
            case(dict(op="run",table=messages,router=dict(r,next=n),steps=[step(verb,arg)]))
    from audit import audit
    audit(case)
    from audit import boundaries
    boundaries(case, S)
    compare()
