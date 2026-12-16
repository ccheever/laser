"""Run just the selected committed K cases. Return at the first mismatch."""
import os, re, subprocess, sys, tempfile
from pathlib import Path as P
name = sys.argv[1]
from join import raw, vectors
laser = os.environ["LASER"]
scratch = tempfile.TemporaryDirectory()
work = P(scratch.name)

groups = {
    "refresh": "refresh_|detach|retry_schedule",
    "browser": "browser_|query_windows|empty_authorization",
    "frame": "frame_|slot_|key_tag|detach|session_projection|release_after_exchange",
    "config": "cfg_|normal_|config_|callback_|query_|scheme_|window_",
    "transport": "wire_|refusal_|transport_|loopback_|body_|receipt_",
    "all": ".*",
}
source = (raw + vectors()).replace("@export_abi\n", "")
decls = {}
for part in re.split(r"(?m)(?=^(?:pub )?(?:fn|const|record|sum) )", source):
    m = re.match(r"(?:pub )?(?:fn|const|record|sum) (\w+)", part)
    if m:
        assert m[1] not in decls
        decls[m[1]] = part
tests = [k for k in decls if re.match("test_oa_(?:" + groups[name] + ")", k)]
assert tests
roots = tests.copy()
used = set()
while roots:
    key = roots.pop()
    if key in used:
        continue
    used.add(key)
    roots.extend(set(re.findall(r"\b\w+\b", decls[key])).intersection(decls) - used)
body = "".join(v for k,v in decls.items() if k in used)
body += "\npub fn oa_screen() -> u32:\n  facets no_gc, fuel\n"
for i, test in enumerate(tests, 1):
    body += f"  if not {test}(): return {i}\n"
path = work/"screen.lsrk"
path.write_text(body + "  return 0\n")
result = subprocess.run([laser, "run", path, "--entry", "oa_screen"], text=True, stdout=subprocess.PIPE)
if result.returncode:
    sys.exit(result.returncode)
failed = int(result.stdout.strip())
if failed:
    sys.exit("failed " + tests[failed-1])
print(name, len(tests), "passed")
