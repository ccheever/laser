"""Additional app-level differential. Never replace the pinned release archive."""
import hashlib, json, os, re, subprocess
from pathlib import Path as P

TEST="release_publications_keep_every_byte"


def publication(work, reference):
    # Use the actual test exe from the corresponding unfiltered Cargo run.
    label="reference-scoped" if reference else "scoped"
    log=(work/(label+".log")).read_text()
    binary=P(re.search(r"Running tests/omitted.rs \((.+)\)",log)[1])
    control=work/"control.json"
    target=work/"linked-publications.json"
    env=dict(os.environ)
    env.pop("EXACT_OMITTED_RELEASE_RECORD",None)
    if reference:
        # The standard test has *already* checked all the archived rows.
        # Use its complete set of accepted names to take a new observation
        # in scratch. Do not run the adapter in recording mode.
        names=sorted(set(re.findall(r"(?m)^(apps/[^:\n]+): .*; run EXACT_OMITTED_RELEASE_RECORD=",log)))
        accepted=int(re.search(r"release publications: accepted (\d+)/",log)[1])
        if len(names)!=accepted:
            raise ValueError("unexpected release fixture inventory")
        env["EXACT_OMITTED_RELEASE_RECORD"]=",".join(names)
        control=work/"empty.json"
        control.write_text("{}")
        target=work/"control.json"
    target.unlink(missing_ok=True)
    env.update(EXACT_OMITTED_RELEASE_EXPORT=str(target),EXACT_OMITTED_RELEASE_CONTROL=str(control))
    p=subprocess.run([binary,TEST,"--exact","--nocapture"],env=env,cwd=work/"reference/web",
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(label+"-publication.log")).write_text(p.stdout)
    if p.returncode or not target.is_file():
        message=p.stdout.replace(str(work),"$TMPDIR").replace(str(P.home()),"$HOME")
        P("oracle",label+"-publication-failure.txt").write_text(message)
        print(message[-1200:],flush=True)
        return False
    return True


def compare(work,stage):
    actual=work/"linked-publications.json"
    control=work/"control.json"
    stage["commands"].extend(["python3 -B oracle/paired.py", "<linked omitted> "+TEST+" --exact --nocapture (control from scratch Rust export)"])
    result=stage["publication_comparison"]=dict(matched=False)
    if not control.is_file() or not publication(work,False):return False
    rows=json.loads(control.read_text())
    assert rows==json.loads(actual.read_text())
    files=[item for row in rows.values() for item in row["files"].values()]
    result.update(matched=True,apps=len(rows),files=len(files),raw=sum(f["raw"] for f in files),
                  sha256=hashlib.sha256(control.read_bytes()).hexdigest())
    P("oracle/publications.jsonl").write_text("".join(json.dumps([k,v],separators=(",",":"))+"\n" for k,v in sorted(rows.items())))
    print("paired",result,flush=True)
    return True


if __name__=="__main__":
    assert publication(P(os.environ["CARGO_TARGET_DIR"])/"webcss",True)
