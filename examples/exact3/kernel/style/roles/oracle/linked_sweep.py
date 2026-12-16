"""Sweep one linked file using only its fixed vectors and dependencies."""
from pathlib import Path
import csv, hashlib, json, os, re, runpy, shutil, subprocess, sys

here=Path("roles/oracle")
def sha(data):
    return hashlib.sha256(data).hexdigest()

def session_tests():
    from focus import focus
    src=(here/"session.lsrk").read_text()
    tests=(here/"refusal.lsrk").read_text()+"\n"+(here/"replay.lsrk").read_text()+"\n"+(here/"extra/boundaries.lsrk").read_text()
    names="ks_replay_session test_ks_roles_bad_batches test_ks_roles_scope_actions test_ks_roles_unbound_site test_ks_roles_site_order"
    marker="\n// Only session tests.\n"
    src+=focus(tests+marker,marker,names)
    for i,line in enumerate((here/"vectors.txt").read_text().splitlines()):
        raw=bytes.fromhex(line.split()[1])
        mode=int.from_bytes(raw[:4],"little")
        if mode not in (3,9,10,11): continue
        n=int.from_bytes(raw[4:8],"little")
        def lit(s): return 'b"'+''.join('\\x%02x'%x for x in s)+'"'
        fields=f's: {lit(raw[84:84+n])},t: {lit(raw[84+n:])}'
        if mode!=11: fields=f'v: {lit(raw[12:84])},'+fields
        if mode==3: call="ks_replay_session("
        elif mode==11: call="ks_replay_registration("
        else: call=f"ks_replay_session_rows(mode: {mode},"
        src+=f"\n@export_abi\nfn test_ks_linked_{i}() -> bool:\n\treturn {call}{fields})\n"
    return src

def stage(name):
    from focus import focus
    runner=runpy.run_path(str(here/"linked.py"))
    body=runner["code"]()
    unit=here.parent/name
    direct=re.sub('^from .* import .*$', '',unit.read_text(),flags=re.M)
    tests=session_tests() if name=="session.lsrk" else (here/"extra"/name).read_text()
    before,after=focus(body,direct,tests).split(direct)
    work=Path(os.environ["CARGO_TARGET_DIR"])/"roles-faults"/name[:-5]
    work.mkdir(parents=True,exist_ok=True)
    (work/"before").write_text(before)
    (work/"after").write_text(after+"\n"+tests)
    shutil.copy("oracle/wasm.mjs",work)
    stamps={str(p):sha(p.read_bytes()) for p in [unit,here/"linked.py",here/"linked_sweep.py",
           here/"targeted.py",here/"vectors.txt",Path("oracle/focus.py"),Path("oracle/wasm.mjs")]}
    stamps.update(compiler=os.environ["LASER_PIN"],before=sha(before.encode()),after=sha(after.encode()),tests=sha(tests.encode()))
    return work,stamps

def check(name):
    work,stamps=stage(name)
    table=here/("linked_"+name[:-5]+".tsv")
    cache=table.with_suffix(".json")
    if not cache.exists() or json.loads(cache.read_text())["inputs"]!=stamps:
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/targeted.py '
        args=["kmutate","roles/"+name,"--root","roles","--max","40","--jobs","2",
              "--fast",cmd+"--fast","--run",cmd+"--run","--out",str(work/"results.tsv")]
        (work/"results.tsv").unlink(missing_ok=True)
        status=subprocess.run(args,env=dict(os.environ,KS_FILE=name,KS_UNIT=str(work)))
        assert status.returncode in (0,1) and stage(name)[1]==stamps
        shutil.copy(work/"results.tsv",table)
        cache.write_text(json.dumps(dict(inputs=stamps,sha256=sha(table.read_bytes()),
                  command=args[:-1]+["$CARGO_TARGET_DIR/roles-faults/"+work.name+"/results.tsv"]),indent=2)+"\n")
    data=json.loads(cache.read_text())
    assert data["sha256"]==sha(table.read_bytes())
    rows=list(csv.DictReader(table.read_text().splitlines(),delimiter='\t'))
    assert len(rows)==40 and all(r["file"]==name and r["result"] in ("refused","SURVIVED") for r in rows)
    return rows,data

if __name__=="__main__":
    sys.path.insert(0,str(Path("oracle").resolve()))
    names=sys.argv[1:]
    sys.argv[1:]=[]
    for name in names: check(name)
