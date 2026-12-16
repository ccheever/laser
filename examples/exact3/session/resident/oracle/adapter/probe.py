"""Run committed Rust vectors with the generated bindings, then bypass each one."""
import json
from pathlib import Path
import re


def probe(dest, entries, run):
    tests = []
    for line in Path("oracle/vectors.jsonl").read_text().splitlines():
        tag, *args = json.loads(line)
        if tag == "mount":
            site, uid, addr, want, use = args
            tests.extend([
                f"assert_eq!(ses_resident_mount({site},{str(uid is not None).lower()},{uid or 0},9).unwrap().address,{addr});",
                f"assert_eq!(ses_resident_site({addr}).unwrap(),{want});",
                f"assert_eq!(ses_resident_use({addr}).unwrap(),{use if use is not None else 2**32});",
            ])
        if tag == "digest":
            seed, word, digest = args
            tests.append(f"assert_eq!(ses_resident_digest({seed},b{json.dumps(word)}).unwrap(),{digest});")
    tests.append(Path("oracle/adapter/probes.rs").read_text())
    wrappers = (dest/"resident.rs").read_text()
    for entry in entries:
        pattern = rf"^pub fn {entry}\(.*?\) -> Result<.*?> \{{"
        wrappers, n = re.subn(pattern, lambda m: m[0]+
            f'\nif std::env::var("RESIDENT_SKIP").as_deref()==Ok("{entry}") {{return Ok(Default::default())}}',
            wrappers, flags=re.M)
        assert n == 1
    (dest/"probe.rs").write_text(wrappers + "\nfn main() {\n" + "\n".join(tests) + "\n}\n")
    run("rustc", "--edition=2021", "probe.rs", "-Lnative=.", "-lstatic=resident")
    run("./probe")
    for entry in entries:
        p = run("env", "RESIDENT_SKIP="+entry, "./probe", check=False)
        assert p.returncode and "assertion" in p.stderr, entry
    return entries
