"""Audit the actual Cargo overlay and trace successful foreign calls."""
import hashlib
import json
from pathlib import Path
import re
import sys

root=Path("integration/scene")
manifest=Path(__file__).with_name("forwarders.json")
log=Path("scene-integration.calls").resolve()
call=re.compile(r"\b(?:ffi|k)::((?:scene|base)_\w+)\(")

def overlay():
    for path in sorted([*root.glob("*.rs"),*(root/"src").glob("*.rs")]):
        body=path.read_text()
        # Also bind upstream callers of shared helpers. The Cargo driver
        # adds exactly this cache invalidator after admission.
        body=body.removesuffix('\nconst _: &str = env!("SCENE_ADAPTER_RUN");\n')
        if call.search(body) or path.name in {"lib.rs","images.rs","build.rs","sides.rs"}:
            yield str(path.relative_to(root)),body

def fingerprint(body):
    return hashlib.sha256(body.encode()).hexdigest()

if sys.argv[1]=="record":
    # Only for deliberate review of an overlay change. The gate never writes this.
    manifest.write_text(json.dumps({name:fingerprint(body) for name,body in overlay()},indent=2)+"\n")
    sys.exit()

expected=json.loads(manifest.read_text())
files=dict(overlay())
for name in sorted(set(expected)|set(files)):
    if name not in files or fingerprint(files[name])!=expected.get(name):
        print("changed forwarding body",name,file=sys.stderr)
        sys.exit(23)
if sys.argv[1]=="admit":
    sys.exit(0)
targets={m[1] for body in files.values() for m in call.finditer(body)}

if sys.argv[1]=="instrument":
    from fallback import controls
    rejected=controls(root,files,call)
    print("rejected overlay edits",rejected,flush=True)
    log.write_text("")
    abi=Path("abi/scene.rs").read_text()
    for target in sorted(targets):
        start=abi.index(f"let st = unsafe {{ laser_{target}(")
        end=abi.index("LaserError::from_status(st)?;",start)+len("LaserError::from_status(st)?;")
        # Process-local Once avoids a file open per pixel or per node.
        trace='''
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).open(env!("SCENE_CALLS")).unwrap();
        f.write_all(b"TARGET\\n").unwrap();
    });'''.replace("TARGET",target)
        abi=abi[:end]+trace+abi[end:]
    Path("instrumented.rs").write_text(abi)
elif sys.argv[1]=="verify":
    observed=set(log.read_text().splitlines())
    print("observed integration calls"," ".join(sorted(observed)),flush=True)
    assert targets==observed,("missing or unexpected successful calls",sorted(targets^observed))
    print("integration call audit passed",flush=True)
else:
    sys.exit("invalid operation")
