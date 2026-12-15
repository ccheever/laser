"""Keep earlier seeded edits only for the identical replay and production closure."""
import hashlib
import json
from pathlib import Path


def inputs(group,code):
    files=sorted((group/"oracle").glob("*.lsrk"))
    files+=[group/"oracle/mutations.tsv"]
    if group.name=="mesh":
        files.extend(group/"oracle"/f for f in ("tables.txt","features.txt","codec.hex","replay.mjs"))
    else:
        files.extend([group/"oracle/vectors.txt",Path("oracle/group.mjs")])
    return dict(replay=hashlib.sha256(code.encode()).hexdigest(),
                files={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files})


def check_seeds(group,code,evidence,execute):
    cache=group/"seeds.json"
    expected=inputs(group,code)
    names=[line.split("\t")[0].split("@")[0]
           for line in (group/"oracle/mutations.tsv").read_text().splitlines()]
    saved=json.loads(cache.read_bytes()) if cache.is_file() else {}
    if (saved.get("inputs")==expected and saved.get("production")==evidence["sha256"]
            and saved.get("rejected")==names and saved.get("exact3")==evidence["exact3"]):
        print("Reusing",len(names),"seed rejections on",saved["compiler"],flush=True)
        evidence["seed_compiler"]=saved["compiler"]
        evidence["seeds_sha256"]=hashlib.sha256(cache.read_bytes()).hexdigest()
        return names
    actual=execute()
    assert actual==names
    saved=dict(inputs=expected,compiler=evidence["compiler"],exact3=evidence["exact3"],
               production=evidence["sha256"],rejected=actual)
    cache.write_text(json.dumps(saved,indent=2)+"\n")
    return actual
