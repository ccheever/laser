"""Join the tree K with the committed Rust vectors and replay them under
`laser test` in three arms. Used by run.py and, from a mutated copy of
this directory, by kmutate:

    kmutate FILE.lsrk --root <tree> --run 'python3 oracle/replay.py'

Under kmutate the tree is the working directory (KMUTATE_ROOT); shared K
from the crate lead and the pose and world groups, which no mutation
touches, comes from TREE_CORE (default: the tree's parent).
"""
import os, re, struct, subprocess, sys
from pathlib import Path


def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'


def sources(folder, manifest="join"):
    return "".join((folder/p).read_text().rstrip()+"\n" for p in (folder/manifest).read_text().splitlines() if p)


def join(tree, core):
    pre=sources(core,"base/join")+sources(core,"base/data.join")+sources(core/"world")+sources(core/"pose")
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
        forged=len(forged),query_loads=len(charges),capacities=len(capacities))
    return tests, counts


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
    result=subprocess.run([laser,"test","tests.lsrk","--target=native64"],cwd=work,
        stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/"tests.log").write_text(result.stdout)
    count=tests.count("pub fn test_gc_")
    ok=result.returncode==0 and f"{count}/{count} passed" in result.stdout
    if not ok:
        print(result.stdout[-2000:])
    sys.exit(0 if ok else 1)


if __name__=="__main__":
    main()
