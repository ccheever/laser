from pathlib import Path
import os,struct,subprocess,collections
d=Path(os.environ["OUT_DIR"])
ref=d/"ref/layout/unit"
original=(ref/"tests/unit_throughout.rs").read_text()
for name in ("declared","gate_tests_reading_the_workspace","table","verdict","typed_sites","mentions_float"):
    assert original.count("\nfn "+name+"(")==1,name
    original=original.replace("\nfn "+name+"(","\nfn original_"+name+"(")
# Preserve the original include_str and the input path of the gate test.
probe=ref/"tests/harvest.rs"
probe.write_text(original+"\n"+Path("oracle/audit_record.rs").read_text())
log=d/"audit.bin"
log.write_bytes(b'')
os.environ.update(CARGO_MANIFEST_DIR=str(ref),CARGO="cargo",AUDIT_LOG=str(log))
subprocess.run(["rustc","--test","-O","--edition","2021",str(probe),"-o",str(d/"audit-trace")],check=True)
subprocess.run([str(d/"audit-trace"),"--test-threads=1"],check=True)
probe.unlink()
raw=log.read_bytes()
p=0
rows={}
while p<len(raw):
    row=[]
    for _ in range(3):
        n=struct.unpack_from("<I",raw,p)[0]
        p+=4
        row.append(raw[p:p+n])
        p+=n
    rows[tuple(row)]=None
def literal(b):
    return 'b"'+''.join('\\x%02x'%c for c in b)+'"'
k=(d/"audit.lsrk").read_text()+Path("oracle/audit_replay.lsrk").read_text()
ops=["declared","gate","table","mentions","typed","compiled","verdict","inventory","utf8"]
with (d/"utf8.txt").open("w") as out:
    for op,x,y in rows:
        if op==b"utf8": print(x.hex(),int(y),file=out)
small=k
start=len(k)
for i,(op,x,y) in enumerate(rows):
    test=f'fn test_lu_audit_{op.decode()}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn lu_replay_audit(op: {ops.index(op.decode())}, s: {literal(x)}, expected: {literal(y)})\n'
    k+=test
    if len(x)<6000: small+=test
(d/"audit_compact.lsrk").write_text(small)
assert small[start:]==Path("oracle/audit_edges.lsrk").read_text()
print(collections.Counter(r[0] for r in rows))
(d/"audit_tests.lsrk").write_text(k)
