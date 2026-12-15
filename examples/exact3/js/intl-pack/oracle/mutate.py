"""Join the transitive K dependencies of each committed replay in a kmutate copy."""
from pathlib import Path
import os, re, subprocess, sys
target = sys.argv[1]
modules = Path("oracle/modules").read_text().split()
vectors = Path("oracle/vectors.txt").read_text()
vectors += "\n" + Path("oracle/boundaries.lsrk").read_text()
if target in {"entry", "baked", "tables"}:
    # Full pinned provider data. Compare all bytes including the empty filters.
    import hashlib
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "k-intl-pack"
    ref = work / "ref/js/intl-pack"
    os.environ["PATH"] = str(work)+os.pathsep+os.environ["PATH"]
    digests = Path("oracle/blobs.sha256").read_text().splitlines()
    assert len(digests)==6
    for i, digest in enumerate(digests):
        assert hashlib.sha256((ref/f"{i}.blob").read_bytes()).hexdigest()==digest
    modules += ["baked.lsrk","entry.lsrk"]
    source = "\n".join(Path(f).read_text() for f in modules)
    Path("joined.lsrk").write_text(re.sub(r"^from .*\n","",source,flags=re.M))
    subprocess.run([os.environ["LASER"],"build","joined.lsrk","--lean","--release","--target=wasm32",
        "--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","joined.wasm"],check=True)
    subprocess.run(["node","oracle/full.js","joined.wasm",ref],check=True)
    sys.exit(0)
prefixes = {
    "locale": ("jp_bitmap","jp_pack_","jp_calendar_", "jp_error_"),
    "pack": ("jp_pack_","jp_short","jp_payload_","jp_storage","jp_filters","jp_calendar_"),
    "tags": ("jp_components","jp_languages","jp_error_","jp_accept_","jp_calendar_"),
}
joined = "\n".join(Path(f).read_text() for f in modules) + "\n" + vectors
joined = re.sub(r"^(?:@export_abi|from .*)\n", "", joined, flags=re.M)
matches = list(re.finditer(r"^(?:pub )?(?:fn|const|record|sum) (\w+)",joined,re.M))
parts = {}
for i,m in enumerate(matches):
    assert m[1] not in parts
    parts[m[1]] = joined[m.start():matches[i+1].start() if i+1<len(matches) else None]
tests = [name for name in parts if name.startswith('test_') and name[5:].startswith(prefixes[target])]
assert tests
used = set()
stack = list(tests)
while stack:
    name = stack.pop()
    if name not in used:
        used.add(name)
        stack.extend(n for n in re.findall(r"\b\w+\b",parts[name]) if n in parts)
code = "\n".join(v for k,v in parts.items() if k in used)
code += "\npub fn replay_all() -> u32:\n"
code += "".join("\tif not "+name+"(): return 0\n" for name in tests)
code += "\treturn 12345\n"
Path("joined.lsrk").write_text(code)
r = subprocess.run([os.environ["LASER"],"run","joined.lsrk","--entry","replay_all"],text=True,stdout=subprocess.PIPE,check=True)
assert r.stdout.strip()=="12345",r.stdout
