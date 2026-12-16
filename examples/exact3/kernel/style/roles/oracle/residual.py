"""Check every additional sweep. Replay ambiguous operator locations individually."""
from pathlib import Path
import csv, json, os, re, runpy, shutil, subprocess, sys, tempfile

here=Path("roles/oracle")


def extra(name):
    if name!="views.lsrk": return replay(name)
    # Adding lifetime pulls in ks_wide_mark. The lead focus extractor
    # consequently changes the leading comment of the next declaration.
    # Verify that only comments differ, then use the exact stamped closure.
    units=runpy.run_path(str(here/"linked_sweep.py"))
    def code():
        work,_=units["stage"](name)
        return [re.sub(r"(?m)^//.*\n","",(work/p).read_text()) for p in ("before","after")]
    live=code()
    root=Path.cwd()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
        dest=Path(d)
        for p in root.iterdir():
            if p.name!="roles": (dest/p.name).symlink_to(p)
        shutil.copytree("roles",dest/"roles")
        manifest=dest/"roles/SOURCES.txt"
        manifest.write_text(manifest.read_text().replace("lifetime.lsrk\n",""))
        try:
            os.chdir(dest)
            assert code()==live,"changed views dependencies"
            return replay(name)
        finally:
            os.chdir(root)

def replay(name):
    linked=name in ("views.lsrk","lifetime.lsrk")
    units=runpy.run_path(str(here/("linked_sweep.py" if linked else "targeted.py")))
    rows,data=units["check"](name)
    work,stamp=units["stage"](name)
    before=(work/"before").read_text()
    after=(work/"after").read_text()
    source=re.sub('^from .* import .*$', '', (here.parent/name).read_text(), flags=re.M)
    tests=here/"extra"/name.replace(".lsrk",".rs")
    output=work/"abi"
    output.mkdir(exist_ok=True)
    def run(body):
        src=work/"unit.lsrk"
        src.write_text(before+body+after)
        obj=work/"libunit.a"
        result=json.loads(subprocess.check_output([os.environ["LASER"],"build",src,"--lean",
            "--emit-abi",output,"--static-lib",obj,"--json"]))
        assert result["ok"] and result["verification_mode"]=="lean4"
        test=work/"abi_test.rs"
        test.write_text((output/"unit.rs").read_text()+"\n"+tests.read_text())
        exe=work/"abi_test"
        subprocess.run(["rustc","--edition=2021","-Anon_snake_case",test,"-Lnative="+str(work),"-lstatic=unit","-o",exe],check=True)
        trial=subprocess.run([exe],cwd=work,capture_output=True)
        return trial.returncode,trial.stderr
    eq=list(csv.DictReader((here/"extra/equivalent.tsv").read_text().splitlines(),delimiter="\t"))
    stats=dict(seeded=len(rows),refused=0,additional=0,equivalent=0)
    code,err=run(source)
    assert not code,err
    seen=set()
    for row in rows:
        if row["result"]=="refused":
            stats["refused"]+=1
            continue
        if any(all(row[k]==a[k] for k in ("file","line","was","became")) and a["reason"] for a in eq):
            stats["equivalent"]+=1
            continue
        lines=source.splitlines(keepends=True)
        i=int(row["line"])-1
        original=lines[i]
        assert row["source"]==original.strip() and row["was"] in original
        pattern=re.escape(row["was"])
        if row["was"].isidentifier(): pattern=r"\b"+pattern+r"\b"
        if row["was"] in ("<",">"): pattern+="(?!=)"
        matches=list(re.finditer(pattern,original))
        assert matches
        for m in matches:
            lines[i]=original[:m.start()]+row["became"].replace("(removed)", "")+original[m.end():]
            key=(i,lines[i])
            if key in seen: continue
            seen.add(key)
            code,err=run("".join(lines))
            assert code and b"panicked" in err,(row,m.start(),err)
        stats["additional"]+=1
    print(name,stats,flush=True)
    return dict(counts=stats,tests=str(tests),**data)

if __name__=="__main__":
    sys.path.insert(0,str(Path("oracle").resolve()))
    name=sys.argv.pop()
    extra(name)
