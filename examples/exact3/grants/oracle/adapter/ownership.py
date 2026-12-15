"""Check all staged grant modules and refuse skipped K calls individually."""
from hashlib import sha256
import json, os, re, subprocess
from pathlib import Path

here = Path(__file__).resolve().parent
work = Path(os.environ["GR_WORK"])
stage = work / "integration/grants"
root = Path(os.environ["RUST_TREE"]) / "grants/src"
manifest = here / "delegation.json"
files = "lib local presence process sha256 subsumes windows_path policy_parse policy".split()

def entries(body):
    return sorted(set(re.findall(r'\b(gr_\w+)\s*\(', body)))

def signature(body):
    return dict(sha256=sha256(body.encode()).hexdigest(), calls=entries(body))

def signature_manifest():
    return {name:row['sha256'] for name,row in json.loads(manifest.read_text()).items()}

def verify():
    reviewed = json.loads(manifest.read_text())
    assert sorted(reviewed) == sorted(files)
    calls = set()
    for name in files:
        path = name + ".rs"
        actual = (stage / "src" / path).read_text()
        original = (root / path).read_text()
        def check(body):
            if re.search(r'#\[derive\([^]]*\b(?:Serialize|Deserialize)\b', body):
                raise ValueError(f"{path}: Rust codec in bridge")
            if not entries(body) or signature(body) != reviewed[name]:
                raise ValueError(f"{path}: K calls or reviewed adapter source changed")
        check(actual)
        if name not in ("lib", "policy"):
            tail = original[original.index("#[cfg(test)]"):] if "#[cfg(test)]" in original else ""
            assert actual == (here / path).read_text() + "\n" + tail, path
        # Feed a complete Rust fallback to the very same verifier. A pass
        # on these modules would leave a behaviorally correct bypass.
        try:
            check(original)
        except ValueError:
            pass
        else:
            raise AssertionError("accepted Rust replacement: " + path)
        calls.update(entries(actual))
    return sorted(calls)

def instrument():
    # Only the unit test build includes these wrappers. The dependent,
    # examples, public API and boundary tests use the untouched bindings.
    original = (work / "native/grants.rs").read_text()
    def insert(match):
        name = match[1]
        return match[0] + '''
    if std::env::var("GR_SKIP_K").as_deref() == Ok("''' + name + '''") {
        eprintln!("skipping K entry ''' + name + '''");
        return Err(LaserError::Fail(911));
    }
'''
    body = re.sub(r'(?m)^pub fn (gr_\w+)\([^\n]*\) -> Result<[^\n]+> \{', insert, original)
    (work / 'probe-bindings.rs').write_text(body)

def skipped():
    required = verify()
    info = subprocess.check_output([
        'cargo','test','--offline','--locked','--release','--manifest-path',
        str(stage / 'Cargo.toml'),'--lib','--no-run','--message-format=json',
    ], text=True)
    [exe] = [item["executable"] for item in map(json.loads,info.splitlines())
             if item.get("executable") and item["target"]["name"] == "exact_grants"]
    env = {k:v for k,v in os.environ.items() if k!='GR_SKIP_K'}
    cmd = [exe,'--test-threads=1']
    subprocess.run(cmd,check=True,env=env,stdout=subprocess.DEVNULL)
    refused = []
    for name in required:
        result = subprocess.run(cmd,env=dict(env,GR_SKIP_K=name),text=True,
                                stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if result.returncode == 101 and f"skipping K entry {name}\n" in result.stdout and "Fail(911)" in result.stdout:
            refused.append(name)
        else:
            print("Missing skip failure", name, result.returncode, flush=True)
    assert refused == required, set(required)-set(refused)
    (work / 'skips.json').write_text(json.dumps(refused))
    print(len(files), "Rust replacements and",len(refused),"skipped K entries refused")

if __name__ == "__main__":
    skipped()
