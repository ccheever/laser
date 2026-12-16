"""Join the tree K with the committed Rust vectors and replay them under
`laser test` in three arms. Used by run.py and, from a mutated copy of
this directory, by kmutate:

    kmutate FILE.lsrk --root <tree> --run 'python3 oracle/replay.py'

Under kmutate the tree is the working directory (KMUTATE_ROOT); shared K
from the crate lead and the pose and world groups, which no mutation
touches, comes from TREE_CORE (default: the tree's parent).
"""
import json, os, re, struct, subprocess, sys
from pathlib import Path


def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'


def sources(folder, manifest="join"):
    return "".join((folder/p).read_text().rstrip()+"\n" for p in (folder/manifest).read_text().splitlines() if p)


def look(core):
    """The shared K tree joins, with its exports made private as the crate
    join makes them: the look buffer the World's Shown publisher borrows,
    and the published game/data records, shapes, values and diagnostics."""
    # Import from the crate lead's directory without writing bytecode there.
    sys.dont_write_bytecode=True
    sys.path.insert(0, str(core/"oracle"))
    from shared import internal
    # Tree's codec reads and writes through the published game/data graph.
    return "".join(internal(core/"shared"/name).rstrip()+"\n" for name in
        ("look_buffer.lsrk","records.lsrk","shapes.lsrk","values.lsrk","diagnostics.lsrk"))


def join(tree, core):
    pre=sources(core,"base/join")+sources(core,"base/data.join")+look(core)+sources(core/"world")+sources(core/"pose")
    return pre, pre+sources(tree)


def assemble(tree, core, vectors):
    """The replay tests for the committed vectors, and their counts."""
    rows=[r for r in vectors if r[0].isdigit()]
    saved=[r.split()[1:] for r in vectors if r.startswith("v ")]
    data=b''.join(struct.pack("<7Q",*map(int,r.split())) for r in rows)
    tests="const GC_TREE_CURSORS: Slice[u8]="+literal(data)+"\n"+(tree/"oracle"/"replay.lsrk").read_text()
    from math_cases import between
    turns=[r for r in vectors if r.startswith("b ")]
    blob=literal(b"".join(struct.pack("<33I",*map(int,r.split()[1:])) for r in turns))
    tests+=between(tree)+"const GC_TREE_BETWEEN: Slice[u8]="+blob+"\n"+(tree/"oracle"/"between.lsrk").read_text()
    tests+=(core/"schema/registry.lsrk").read_text()+"\n"+(tree/"oracle"/"registration.lsrk").read_text()
    registrations=[r.split()[1:] for r in vectors if r.startswith("l ")]
    for i,(code,index,*ids) in enumerate(registrations):
        blob=literal(b"".join(struct.pack("<Q",int(x)) for x in ids))
        tests+=f"\npub fn test_gc_tree_registration_{i}() -> bool:\n\treturn gc_tree_registration(v: {blob}, code: {code}, index: {index})\n"
    tests+=(tree/"oracle"/"inspection.lsrk").read_text()
    signatures=[r.split()[1:] for r in vectors if r.startswith("s ")]
    assert len(signatures)==3
    for i,(status,count,found,raw) in enumerate(signatures):
        blob=literal(bytes.fromhex(raw))
        tests+=f"\npub fn test_gc_tree_signatures_{i}() -> bool:\n\treturn gc_tree_inspect(bytes: {blob}, count: {count}, found: {found})=={status}\n"
    tests+=(tree/"oracle"/"private.lsrk").read_text()
    tests+=(tree/"oracle"/"stream.lsrk").read_text()
    tests+=(tree/"oracle"/"branches.lsrk").read_text()
    for i,case in enumerate(saved):
        blob=literal(b"".join(struct.pack("<Q",int(x)) for x in case))
        tests+=f"\npub fn test_gc_tree_saved_{i}() -> bool:\n\treturn gc_tree_replay_validation({blob})\n"
    messages=[r.split(" ",4)[1:] for r in vectors if r.startswith("m ")]
    for code,c,p,message in messages:
        tests+=f"\npub fn test_gc_tree_text_{code}() -> bool:\n\treturn gc_tree_text(code: {code}, child: {c}, parent: {p}, expected: {literal(message.encode())})\n"
    tests+=(tree/"oracle"/"forged.lsrk").read_text()
    forged=[r.split()[1:] for r in vectors if r.startswith("f ")]
    for i,case in enumerate(forged):
        blob=literal(b"".join(struct.pack("<Q",int(x)) for x in case))
        tests+=f"\npub fn test_gc_tree_forged_{i}() -> u32:\n\treturn gc_tree_replay_forged({blob})\n"
    encodings=[r.split()[1:] for r in vectors if r.startswith("e ")]
    for i,(parent,prev,next_,first,last,present,raw) in enumerate(encodings):
        tests+=(f"\npub fn test_gc_tree_encode_{i}() -> bool:\n\treturn gc_tree_encoded(parent: {parent}, prev: {prev}, "
            f"next: {next_}, first: {first}, last: {last}, some: {present}, expected: {literal(bytes.fromhex(raw))})\n")
    tests+=(tree/"oracle"/"codec.lsrk").read_text()
    shapes=[r.split()[1:] for r in vectors if r.startswith("h ")]
    abouts=[r.split()[1:] for r in vectors if r.startswith("a ")]
    assert len(shapes)==len(abouts)==2
    for which,wire,names,types in shapes:
        tests+=(f"\npub fn test_gc_tree_codec_shape_{which}() -> bool:\n\treturn gc_tree_codec_shape_is(which: {which}, "
            f"wire: {literal(bytes.fromhex(wire))}, names: {literal(bytes.fromhex(names))}, types: {literal(bytes.fromhex(types))})\n")
    for which,form,name,count,*depths in abouts:
        assert int(count)==len(depths)
        tests+=(f"\npub fn test_gc_tree_codec_about_{which}() -> bool:\n\treturn gc_tree_codec_about_is(which: {which}, form: {form}, "
            f"name: {literal(bytes.fromhex(name))}, depths: {literal(bytes(map(int,depths)))})\n")
    matrices=[r.split()[1:] for r in vectors if r.startswith("w ")]
    for i,(*bits,raw) in enumerate(matrices):
        values=literal(b"".join(struct.pack("<Q",int(x)) for x in bits))
        tests+=(f"\npub fn test_gc_tree_codec_matrix_{i}() -> bool:\n\treturn gc_tree_codec_matrix_written(bits: {values}, "
            f"expected: {literal(bytes.fromhex(raw))})\n")
    # c and p lines: one test per group, its cases packed as codec.lsrk reads them.
    def hexed(x): return b"" if x=="-" else bytes.fromhex(x)
    def answer(code,at,what,tag,ty,read,some,*got):
        what=hexed(what)
        return (struct.pack("<3I",int(code),int(at),len(what))+what+struct.pack("<IQ3I",int(tag),int(ty),int(read),int(some),len(got))
            +b"".join(struct.pack("<Q",int(x)) for x in got))
    groups={}
    decodes=0
    for r in vectors:
        kind,*rest=r.split()
        if kind=="c":
            which,group,src,*result=rest
            case=struct.pack("<2I",0xffffffff,0)
        elif kind=="p":
            group,tags,skips,src,*result=rest
            tags=[] if tags=="-" else [int(t) for t in tags.split(",")]
            skips=hexed(skips)
            case=struct.pack(f"<{1+len(tags)}I",len(tags),*tags)+struct.pack("<I",len(skips))+skips
            which,group="0","p"+group
        else:
            continue
        src=hexed(src)
        groups.setdefault(group,[]).append(case+struct.pack("<2I",int(which),len(src))+src+answer(*result))
        decodes+=1
    for group,cases in groups.items():
        blob=literal(struct.pack("<I",len(cases))+b"".join(cases))
        tests+=f"\npub fn test_gc_tree_codec_cases_{group}() -> u32:\n\treturn gc_tree_codec_cases({blob})\n"
    charges=[r.split()[1:] for r in vectors if r.startswith("q ")]
    for n,query,plain in charges:
        tests+=f"\npub fn test_gc_tree_query_load_{n}() -> bool:\n\treturn gc_tree_fan(n: {n}, query: {query}, plain: {plain})\n"
    capacities=[r.split()[1:] for r in vectors if r.startswith("k ")]
    tests+="\npub fn test_gc_tree_capacities() -> bool:\n"
    for n,cap in capacities:
        tests+=f"\tif gc_tree_collected_capacity({n})!={cap}: return false\n"
    tests+="\treturn true\n"
    tests+=(tree/"oracle"/"trace.lsrk").read_text()
    transitions=0
    for i,case in enumerate(sorted(tree.joinpath("oracle").glob("trace*.hex"))):
        raw=bytes.fromhex(case.read_text())
        count,remainder=divmod(len(raw)-320,448)
        assert count>0 and not remainder
        transitions+=count
        blob=literal(raw)
        tests+=f"\npub fn test_gc_tree_edits_{i}() -> u32:\n\treturn gc_tree_trace({blob})\n"
    counts=dict(cursors=len(rows),saved=len(saved),messages=len(messages),between=len(turns),
        registrations=len(registrations),signatures=len(signatures),edits=transitions,
        forged=len(forged),encodings=len(encodings),query_loads=len(charges),capacities=len(capacities),
        codec_shapes=len(shapes),codec_abouts=len(abouts),codec_matrices=len(matrices),codec_decodes=decodes)
    return tests, counts


def laser_test(laser, path, cwd):
    """One `laser test` call under the update 7 rules: the JSON report must
    hold the one entry asked for, complete, with every test run in all
    three arms. Returns the exit status, the report and the failed names."""
    # An hour by default (COMPILER.md update 7: the machines are loaded).
    wait=os.environ.get("TREE_NATIVE_TIMEOUT_MS","3600000")
    cmd=[laser,"test",path,"--target=native64","--json","--native-timeout-ms",wait]
    result=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    (Path(cwd)/(Path(path).stem+".json")).write_text(result.stdout)
    report=json.loads(result.stdout)
    assert report["test_report_version"]==2 and report["entry_errors"]==0, result.stderr[-2000:]
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    [entry]=report["entries"]
    assert entry["path"]==path and entry["status"]=="complete" and entry["error"] is None, entry
    status={t["name"]:t["status"] for t in entry["tests"]}
    assert set(status.values())<={"passed","failed"}, sorted(n for n,v in status.items() if v not in ("passed","failed"))
    failed={n for n,v in status.items() if v=="failed"}
    assert failed=={f["test"] for f in report["failures"]} and report["failed"]==len(failed)
    assert report["passed"]==len(status)-len(failed)
    assert (result.returncode==0)==(report["ok"] and not failed) and result.returncode in (0,1)
    return result.returncode, report, failed


def passes(laser, path, cwd, count):
    """Exit status 0, ok true, and exactly count tests, each passed."""
    code, report, failed=laser_test(laser, path, cwd)
    ok=code==0 and report["ok"] and not failed and report["passed"]==count
    if not ok:
        print(json.dumps(report)[-2000:])
    return ok


def main():
    laser=os.environ["LASER"]
    root=os.environ.get("KMUTATE_ROOT")
    tree=Path(root).resolve() if root else Path(__file__).resolve().parent.parent
    core=Path(os.environ.get("TREE_CORE") or tree.parent).resolve()
    vectors=(tree/"oracle/vectors.txt").read_text().splitlines()
    pre, full=join(tree, core)
    tests, _=assemble(tree, core, vectors)
    work=tree/"replay-work" if root else Path.cwd()
    work.mkdir(exist_ok=True)
    (work/"tests.lsrk").write_text(full+tests)
    count=tests.count("pub fn test_gc_")
    try:
        ok=passes(laser, "tests.lsrk", work, count)
    except (AssertionError, ValueError) as error:
        print("laser test report refused:", repr(error)[-2000:])
        ok=False
    sys.exit(0 if ok else 1)


if __name__=="__main__":
    main()
