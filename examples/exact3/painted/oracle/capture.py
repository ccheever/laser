from pathlib import Path
import os,struct

def harvest(run, cargo, workspace, lane, dest, report):
    origin = lane/"rust/painted/tests"
    tests = workspace/"painted/tests"
    path = dest/"calls"
    path.unlink(missing_ok=True)
    os.environ["PAINT_CAPTURE"] = str(path)
    os.environ["PAINT_ORACLE"] = str(Path("oracle").resolve())
    try:
        for f in origin.glob("*.rs"):
            src = f.read_text().replace("exact_painted::read", "capture::read")
            (tests/f.name).write_text(src+'\nmod capture { include!(concat!(env!("PAINT_ORACLE"),"/harvest.rs")); }\n')
        p = cargo("test","-p","exact-painted","--tests","--no-fail-fast","--","--test-threads=1",check=False)
        (dest/"harvest.log").write_text(p.stdout+p.stderr)
        if p.returncode and ("hidden@1x holds" not in p.stdout or p.stdout.count("test result: FAILED")!=1):
            raise RuntimeError((p.stdout+p.stderr)[-3000:])
    finally:
        for f in origin.glob("*.rs"):
            (tests/f.name).write_bytes(f.read_bytes())
    raw = path.read_bytes()
    pos=0
    cases=[]
    while pos<len(raw):
        rev,full,ok=struct.unpack_from("<Q??",raw,pos)
        pos+=10
        fields=[]
        for _ in range(4):
            size=struct.unpack_from("<I",raw,pos)[0]
            pos+=4
            fields.append(raw[pos:pos+size])
            pos+=size
        cases.append((rev,full,ok,*fields))
    assert pos==len(raw) and cases
    report["harvest_calls"]=len(cases)
    return sorted(set(cases))

def vectors(cases):
    def lit(s):
        return 'b"'+''.join('\\x%02x'%x for x in s)+'"'
    lines=[Path("oracle/replay.lsrk").read_text()]
    for i,(rev,full,ok,rows,pool,colour,want) in enumerate(cases):
        lines.append(f"pub fn test_painted_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn painted_check(revision: {rev}, full: {str(full).lower()}, ok: {str(ok).lower()}, rows: {lit(rows)}, pool: {lit(pool)}, colour: {lit(colour)}, expected: {lit(want)})\n")
    return ''.join(lines)
