"""Rebuild the geometry vectors from the instrumented test copy and replay them."""
import collections
import json
import lzma
from pathlib import Path
import struct
from geo import collect
from workspace import HERE, LASER, OUT, run
from review import block, test


def source():
    paths = Path("core/GEO_SOURCES").read_text().splitlines()
    return "\n".join(line for p in paths for line in Path(p).read_text().splitlines()
                     if not line.startswith('from "')) + "\n"


def encode():
    data = sorted({tuple(map(int, row.split("\t")[1].split()))
                   for row in (OUT / "geo.tsv").read_text().splitlines()})
    assert {d[0] for d in data} == set(range(21))
    assert max(len(row) for row in data) <= 515
    return b"".join(struct.pack(f"<{len(r)}I", *r) for r in data)


def blocks(data):
    funcs, total = [], 0
    at = begin = count = 0
    while at < len(data):
        _, n, k = struct.unpack_from("<III", data, at)
        at += 12 + (n+k)*4
        count += 1
        total += 1
        if at-begin >= 16384 or count >= 256 or at == len(data):
            funcs.append(block(begin, "geometry", data[begin:at], count))
            count = 0
            begin = at
    assert at == len(data)
    return total, funcs


def exercise(buf):
    code = source() + Path("oracle/geo_replay.lsrk").read_text()
    n, cases = blocks(buf)
    print("geometry", n, "vectors in", len(cases), "blocks")
    return test(code, cases, "geometry")


def library(extra="", dest="geoabi"):
    folder = OUT / dest
    folder.mkdir(exist_ok=True)
    body = source() + Path("core/alignment.lsrk").read_text() + "\n"
    body += "\n".join(s for s in Path("core/distribution.lsrk").read_text().splitlines()
                       if not s.startswith('from "')) + "\n"
    body += extra
    if "fn fx_layout_line(" in body:
        import seams
        for path in seams.paths():
            if path.stem=="solver" and "fn fx_f_open(" not in body:
                continue
            body += "\n".join(line for line in path.read_text().splitlines()
                               if not line.startswith('from "')) + "\n"
    if "pub record FxPending:" in body:
        # The public Rust caller needs a binding for the owner's flow
        # projection. Expose that function only in the generated ABI.
        body += Path("vendor/layout/api/graph/payload.lsrk").read_text() + "\n"
        projection = Path("vendor/layout/api/projection.lsrk").read_text()
        entry = "fn la_session_store_flow("
        assert projection.count(entry)==1
        body += projection.replace(entry, "@export_abi\n" + entry) + "\n"
    (folder / "flex.lsrk").write_text(body)
    import hashlib
    evidence = {"sha256": hashlib.sha256(body.encode()).hexdigest(), "targets": {}}
    for target in ("native64", "wasm32"):
        args = ["flex.lsrk", "--lean", "--target="+target, "--json"]
        verified = json.loads(run(LASER, "verify", *args, cwd=folder, log=dest+"-"+target+"-verify.json").stdout)
        assert verified["ok"] and verified["lean_certify_ok"]
        flags = ["--emit-abi", "."] if target == "native64" else []
        build = json.loads(run(LASER, "build", *args, "--release", *flags, cwd=folder,
                               log=dest+"-"+target+"-build.json").stdout)
        assert build["ok"]
        approved = verified["lean_approved_sites"]
        total = verified["lean_total_sites"]
        evidence["targets"][target] = dict(approved=approved,total=total,residual=total-approved)
    print("three core modules", evidence)
    return evidence


SEEDS = [
    ("if raw>2147483647: return 2147483647", "if raw>2147483647: return 0"),
    ("if raw< -2147483648: return -2147483648", "if raw< -2147483648: return 0"),
    ("return mode!=0", "return mode==0"),
    ("return axis^1", "return axis"),
    ("FxPair(x: height, y: width)", "FxPair(x: width, y: height)"),
    ("FxPair(x: 3, y: 1)", "FxPair(x: 1, y: 3)"),
    ("FxPair(x: pair.y, y: pair.x)", "FxPair(x: pair.x, y: pair.y)"),
    ("((reverse&1)<<1)", "((reverse&1)<<0)"),
    ("as_i64(inner)-%pos", "as_i64(inner)+%pos"),
    ("+%as_i64(border)", "-%as_i64(border)"),
    ("if item==0: return parent", "if item==0: return 1"),
    ("alignment<=1 and size_tag==0", "alignment<1 and size_tag==0"),
    ("preferred==0", "preferred!=0"),
    ("if (auto_margin&mask)==0", "if (auto_margin&mask)!=0"),
    ("if size_tag==5 and keyword==3", "if size_tag==5 and keyword==2"),
    ("display==5 or display==6", "display==5"),
    ("display>=7 and display<=10", "display>=7 and display<10"),
    ("display>=11 and display<=13", "display>=11 and display<13"),
    ("s.length==0: return 0", "s.length==0: return 1"),
    ("rows[s.head+live]=node", "rows[s.head+live]=0"),
    ("need=hint", "need=8"),
    ("live<=n/2", "live<=n"),
    ("dst.len<=rows.len", "dst.len<rows.len"),
    ("dst[i]=rows[s.head+i]", "dst[i]=rows[i]"),
    ("or s.length>rows.len-s.head: return false", "or s.length>=rows.len-s.head: return false"),
    ("rows[i]=rows[s.head+i]", "rows[i]=rows[i]"),
    ("or dst.len==0", "or dst.len>0"),
    ("if value.tag==LA_LENGTH_VALUE_PERCENT:", "if value.tag==99:"),
    ("and not basis.present:\n\t\toffer=", "and basis.present:\n\t\toffer="),
    ("diagnostic: LA_LENGTHS_BAD_ID, present: false", "diagnostic: LU_NAN_INPUT, present: false"),
    ("if (word&0x7fffffff)>=0x7f800000: return invalid","if (word&0x7fffffff)>=0x7f800000: return none"),
    ("diagnostic: LU_NEEDS_INTRINSIC","diagnostic: LU_NAN_INPUT"),
    ("trimmed: as_u8(d[12])", "trimmed: as_u8(d[12]^15)"),
    ("if pad.diagnostic!=0: return pad.diagnostic","if pad.diagnostic!=0: return 0"),
    ("if d[13]!=0: inset=", "if d[13]==0: inset="),
    ("sizing: d[2], length: r.value.raw", "sizing: d[2]^1, length: r.value.raw"),
    ("if not r.ok: return r.diagnostic","if not r.ok: return 0"),
    ("if (d[93]&bit)!=0", "if (d[93]&bit)==0"),
    ("and (kw or bounds): continue", "and (kw and bounds): continue"),
    ("if not fixed or (d[97]&bit)!=0", "if fixed or (d[97]&bit)!=0"),
    ("if d[0]==LA_WRITING_MODE_VERTICAL_RL", "if d[0]!=LA_WRITING_MODE_VERTICAL_RL"),
    ("if d[5]==LA_FLEX_WRAP_WRAP_REVERSE", "if d[5]!=LA_FLEX_WRAP_WRAP_REVERSE"),
    ("dst[27]=dst[28]^d[1]", "dst[27]=dst[28]"),
    ("dst[25]=bit","dst[25]=0"),
    ("if transfer and (dst[23]&2)==0", "if not transfer and (dst[23]&2)==0"),
    ("if item: return present&(definite|1)", "if item: return present&definite"),
    ("if m[20]==0: return 0","if m[20]==0: return 1"),
    ("return fx_larger(a: n, b: as_i32(m[10+axis]))","return n"),
]


def mutations(n):
    from review import wasm
    code = source() + Path("oracle/geo_replay.lsrk").read_text()
    wasm(code, {"geometry":n})
    survivors = []
    for i,(old,new) in enumerate(SEEDS):
        assert old in code, old
        (OUT/"probe.lsrk").write_text(code.replace(old,new))
        run(LASER,"build","probe.lsrk","--target=wasm32","--release","--lean",
            "--wasm-export","laser_fx_replay_geometry","--wasm-ld-arg","--export=__heap_base","-o","probe.wasm")
        p=run("node",HERE/"oracle/wasm.mjs",f"geometry={n}",success=False)
        if not (p.returncode and "geometry mismatch" in p.stdout and "AssertionError" in p.stdout):
            print("survivor", i, old, p.stdout[:180])
            survivors.append(old)
    assert not survivors, survivors
    print("rejected",len(SEEDS),"geometry mutations")
    return SEEDS


def differential():
    import hashlib
    result = collect()
    data = encode()
    assert data == lzma.decompress(Path("oracle/geometry.xz").read_bytes())
    (OUT/"geometry.bin").write_bytes(data)
    n = 0
    kinds = collections.Counter()
    at = 0
    while at < len(data):
        op, size, length = struct.unpack_from("<III", data, at)
        kinds[op] += 1
        n += 1
        at += (size+length+3)*4
    summary = exercise(data)
    return dict(observation=result, supplemental=1, observations_by_operation=dict(sorted(kinds.items())),
                vectors=n, tests=summary["passed"], arms=summary["arms"],
                sha256=hashlib.sha256(data).hexdigest(), refused=mutations(n),
                commands=["cargo test --offline --locked -p exact-layout-flex --release -- --include-ignored (geometry taps and one supplemental test)",
                          "laser test geometry.lsrk --target=native64 --json",
                          "laser build probe.lsrk --target=wasm32 --release --lean --wasm-export laser_fx_replay_geometry --wasm-ld-arg --export=__heap_base -o probe.wasm",
                          f"node oracle/wasm.mjs geometry={n} (original and each mutation)"])
