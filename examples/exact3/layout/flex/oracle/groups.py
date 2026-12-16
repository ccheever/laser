"""Shared differential machinery for groups with variable-length word traces."""
from collections import Counter
import hashlib
import json
import lzma
from pathlib import Path
import struct
import sys
import geo_gate
from review import block, test, wasm
from workspace import HERE, OUT, LASER, run


def source(name):
    deps = Path(name,"DEPS").read_text().splitlines()
    code = geo_gate.source()+"".join(s+"\n" for p in deps for s in Path(p).read_text().splitlines()
                                     if not s.startswith('from "'))
    if "vendor/layout/api/tree/scan.lsrk" in deps:
        # The page classifier now calls two admission routines. Keep
        # the full admission tree in the joined build and borrow these
        # exact declarations in the smaller standalone group modules.
        owner = Path("vendor/layout/api/tree/admission.lsrk").read_text()
        for fn in ("la_tree_classify", "la_tree_classify_stored"):
            prefix = "@export_abi\npub fn " + fn + "("
            assert owner.count(prefix) == 1
            start = owner.index(prefix)
            code += owner[start:owner.index("\n\n", start)] + "\n"
    for p in Path(name, "SOURCES").read_text().splitlines():
        code += Path(name, p).read_text()+"\n"
    return code


def test_source(name):
    # The frame drives the other groups through requests. Its only
    # direct simple helper is the pure axis conversion. Keep the
    # entire frame implementation in the probe. The production link
    # and integrated tests build the full solver and all dependencies.
    if name=="frame":
        paths=["shared.lsrk","vendor/layout/api/shared.lsrk","vendor/base/006/text.lsrk"]
        code="".join(Path(p).read_text()+"\n" for p in paths)
        api=Path("vendor/layout/api/core/types.lsrk").read_text()
        code+=api[api.index("fn la_writing_mode_is_unsupported("):].split("\n\n",1)[0]+"\n"
        simple=Path("simple/lines.lsrk").read_text()
        code+=simple[simple.index("fn fx_i_before("):].split("\n\n",1)[0]+"\n"
        code+="".join(Path(name,p).read_text()+"\n" for p in Path(name,"SOURCES").read_text().splitlines())
        return code+Path(name,"oracle/replay.lsrk").read_text()
    code=source(name)
    if name in ("layout","support","patch","simple"):
        code+=Path("core/alignment.lsrk").read_text()+"\n"
    if name in ("fast","measure","layout","support","patch","simple"):
        code+="".join(s+"\n" for s in Path("core/distribution.lsrk").read_text().splitlines()
                      if not s.startswith('from "'))
    return code+Path(name,"oracle/replay.lsrk").read_text()


def capture(name):
    rows = set()
    cases = set()
    for line in (OUT/(name+".tsv")).read_text().splitlines():
        case, data = line.split("\t")
        row = tuple(map(int,data.split()))
        assert len(row)==3+row[1]+row[2] and row[1]+row[2]<=(9216 if name=="fast" else 8192)
        cases.add(case)
        rows.add(row)
    print(name, len(cases), "test threads", len(rows), "vectors", Counter(r[0] for r in rows))
    assert rows
    return b"".join(struct.pack(f"<{len(r)}I", *r) for r in sorted(rows)), sorted(cases)


def parse(buf):
    pos = 0
    while pos<len(buf):
        op,n,k = struct.unpack_from("<III",buf,pos)
        end = pos+12+4*(n+k)
        yield op,buf[pos:end]
        pos=end
    assert pos==len(buf)


def blocks(name, buf):
    groups=[]
    chunk=bytearray()
    count=0
    # Sorted adjacent calls share almost all projection words. Emit
    # deltas in the test literals and reset the dictionary at every test.
    # The separate Wasm pass consumes the uncompressed oracle rows.
    previous=[0]*9216
    for op,row in parse(buf):
        _,n,k=struct.unpack_from("<III",row)
        words=struct.unpack_from(f"<{n+k}I",row,12)
        changes=[]
        for i,value in enumerate(words):
            if previous[i]!=value:
                changes.extend([i,value])
                previous[i]=value
        assert tuple(previous[:n+k])==words
        chunk.extend(struct.pack(f"<{4+len(changes)}I",op+256,n,k,len(changes)//2,*changes))
        count+=1
        if len(chunk)>=16384 or count>=128:
            groups.append(block(len(groups),name,chunk,count))
            previous=[0]*9216
            chunk.clear()
            count=0
    if chunk:
        groups.append(block(len(groups),name,chunk,count))
    return groups


def replay(name,buf,only_wasm=False):
    (OUT/(name+".bin")).write_bytes(buf)
    code=test_source(name)
    n=sum(1 for _ in parse(buf))
    wasm(code,{name:n})
    if not only_wasm:
        return test(code,blocks(name,buf),name)


if __name__=="__main__":
    name=sys.argv[1]
    path=Path(name,"oracle",name+".xz")
    if "capture" in sys.argv:
        buf,_=capture(name)
        path.write_bytes(lzma.compress(buf))
    else:
        buf=lzma.decompress(path.read_bytes())
    replay(name,buf,"wasm" in sys.argv)


def negative_controls(name,buf,seeds):
    """Compile each fault successfully, then require an actual refusal."""
    import os
    from concurrent.futures import ThreadPoolExecutor
    from tempfile import TemporaryDirectory

    code = test_source(name)
    n = sum(1 for _ in parse(buf))

    def reject(seed):
        old, new = seed
        assert code.count(old) == 1, old
        # A fault must compile and fail against the exact positive
        # input. Separate outputs keep simultaneous builds independent.
        with TemporaryDirectory(dir=OUT, prefix=name+"-fault-") as folder:
            work = Path(folder)
            (work/(name+".bin")).symlink_to(OUT/(name+".bin"))
            (work/"probe.lsrk").write_text(code.replace(old,new))
            run(LASER,"build","probe.lsrk","--target=wasm32","--release","--lean",
                "--wasm-export","laser_fx_replay_"+name,"--wasm-ld-arg","--export=__heap_base",
                "-o","probe.wasm",cwd=work)
            p = run("node",HERE/"oracle/wasm.mjs",f"{name}={n}",success=False,cwd=work)
            assert p.returncode and "AssertionError" in p.stdout and (
                name+" mismatch" in p.stdout or name+" trap" in p.stdout
            ), (old,p.stdout[:250])
        return old

    jobs = int(os.environ.get("FX_CONTROL_JOBS", "1"))
    assert 1 <= jobs <= 4
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        return list(pool.map(reject, seeds))


def gate(name,library,observe,supplemental,integrate,seeds):
    import os
    import platform
    from workspace import RUST,suite
    from gate import PIN
    report=Path(name,"evidence.json")
    evidence=dict(compiler_pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
                  compiler_sha256=hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
                  rust_pin=PIN,rustc=run("rustc","--version",cwd=RUST).stdout.strip(),host=platform.platform(),ok=False)
    try:
        evidence["rung1"]=dict(commands=["laser verify flex.lsrk --lean --target=<target> --json",
                                            "laser build flex.lsrk --lean --target=<target> --release --json and --emit-abi . on native64"],**library())
        evidence["stock"]=suite(RUST)
        observed=observe()
        assert observed["passed"]==evidence["stock"]["passed"]+supplemental and observed["ignored"]==0
        buf,threads=capture(name)
        assert buf==lzma.decompress(Path(name,"oracle",name+".xz").read_bytes()),"changed oracle"
        replayed=replay(name,buf)
        counts=Counter(op for op,row in parse(buf))
        e=dict(commands=[observed["command"],"laser test "+name+".lsrk --target=native64 --json",
                "laser build probe.lsrk --target=wasm32 --release --lean and node oracle/wasm.mjs "+name+"=N",
                "rebuild seeded faults with --target=wasm32 --release --lean and replay the original vectors"],
                observed=observed,supplemental=supplemental,threads=threads,vectors=sum(counts.values()),
                sha256=hashlib.sha256(buf).hexdigest(),by_operation=dict(sorted(counts.items())),
                tests=replayed["passed"],arms=replayed["arms"],wasm=True)
        evidence["rung2"]=e
        e["refused"]=negative_controls(name,buf,seeds)
        evidence["rung3"]=dict(adapter="oracle/adapter/integrate.py with clang -O3 -ffp-contract=off and llvm-ar",suites=integrate())
        from workspace import compare_suites
        compare_suites(evidence)
        evidence["ok"]=True
    finally:
        report.write_text(json.dumps(evidence,indent=2)+"\n")
