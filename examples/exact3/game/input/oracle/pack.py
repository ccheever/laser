"""Keep exact bytes and owner order, sharing identical transcripts."""
import hashlib, json, pathlib, struct, sys, os
root = pathlib.Path(sys.argv[1])
out = pathlib.Path(os.environ["W"])
seen = {}
calls = 0
manifest = {}
for path in sorted(root.iterdir()):
    data = path.read_bytes()
    at = count = 0
    while at < len(data):
        h = struct.unpack_from("<15I", data, at)
        at += 60 + h[9]+h[10]+4*(h[11]+h[13])+h[14]
        count += 1
    assert at == len(data)
    calls += count
    idx = seen.setdefault(data, len(seen))
    manifest[path.name] = [idx, count]
with (out/"vectors.lsrk").open("w") as f, (out/"bindings_vectors.lsrk").open("w") as b:
    for data, i in seen.items():
        literal = "".join("\\x%02x"%c for c in data)
        test = f'pub fn test_gi_trace_{i}() -> bool:\n\treturn gi_replay(b"{literal}")==0\n'
        f.write(test)
        if data[0] != 10:
            b.write(test)
digest=hashlib.sha256((out/"vectors.lsrk").read_bytes()).hexdigest()
info=dict(calls=calls,traces=len(manifest),distinct=len(seen),sha256=digest)
print(info)
(out/"vectors.json").write_text(json.dumps(info,indent=2))
(out/"manifest.json").write_text(json.dumps(manifest,indent=2))

