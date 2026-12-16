"""Join the transitive K dependencies of each committed replay in a kmutate copy."""
from pathlib import Path
import os, re, subprocess, sys
target = sys.argv[1]
modules = Path("oracle/modules").read_text().split()
vectors = Path("oracle/vectors.txt").read_text()
vectors += "\n" + Path("oracle/boundaries.lsrk").read_text()
if target == "pack": vectors += "\n" + Path("oracle/ordering.lsrk").read_text()
def full_replay():
    # Full pinned provider data. Compare all bytes including the empty filters.
    import hashlib
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "k-intl-pack"
    ref = work / "ref/js/intl-pack"
    os.environ["PATH"] = str(work)+os.pathsep+os.environ["PATH"]
    digests = Path("oracle/blobs.sha256").read_text().splitlines()
    assert digests
    for i, digest in enumerate(digests):
        assert hashlib.sha256((ref/f"{i}.blob").read_bytes()).hexdigest()==digest
    files = modules + ["baked.lsrk","entry.lsrk"]
    source = "\n".join(Path(f).read_text() for f in files)
    Path("joined.lsrk").write_text(re.sub(r"^from .*\n","",source,flags=re.M))
    subprocess.run([os.environ["LASER"],"build","joined.lsrk","--lean","--release","--target=wasm32",
        "--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","joined.wasm"],check=True)
    subprocess.run(["node","oracle/full.js","joined.wasm",ref],check=True)
    sys.exit(0)

if target in {"baked", "tables"}:
    full_replay()
if target == "entry":
    # The full replay shares a max-sized buffer. Test each size independently
    # and direct the original small catalogue vectors through the public entry.
    vectors = vectors.replace("jp_pack(index: JP_SMALL, bank: JP_PAYLOAD, coll: false,",
                              "jp_build(coll: false,")
    vectors = vectors.replace("JP_SMALL", "JP_BASE_INDEX").replace("JP_PAYLOAD", "JP_BASE_BANK")
    vectors += "\n" + Path("oracle/workspace.lsrk").read_text()
    vectors += "\n" + Path("entry.lsrk").read_text()
prefixes = {
    "entry": ("jp_pack_0", "jp_workspace"),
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
if target == "tags":
    # Retain the plain parser and all public vectors. Also inspect its cursor
    # invariant on the last invalid part. Incrementing beyond the final byte
    # would overflow on a full u32-length input, invisible on a short tag.
    parser = parts["jp_parse"].replace("fn jp_parse(", "fn jp_checked_parse(")
    parser = re.sub(r"^(\t+)begin=end\+1$", r"\1if end>=tag.len or tag[end]!=45: return 5\n\1begin=end+1", parser, flags=re.M)
    parts["jp_checked_parse"] = parser
    parts["test_jp_accept_final_part"] = r"""
fn test_jp_accept_final_part() -> bool:
	facets no_gc, fuel
	var loc=IntlTag(lang: 0, script: 0, region: 0, variant: 0, sd: 0)
	// Check the return value as well as the parsed region. A failure
	// normally leaves the region unchanged even if its flag is flipped.
	if jp_subdivision(edit loc:, word: 0x7375): return false
	if jp_subdivision(edit loc:, word: 0x313030): return false
	if jp_subdivision(edit loc:, word: 0x6564636261313030): return false
	if not jp_subdivision(edit loc:, word: 0x64636261313030): return false
	if jp_subdivision(edit loc:, word: 0x78747375): return false
	if loc.region!=0x313030 or loc.sd!=0x64636261313030: return false
	return jp_checked_parse(tag: b"en-b-ab-\xc4\xb0", edit loc:)==0
"""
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
if target == "entry":
    full_replay()
