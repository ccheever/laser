import json
from pathlib import Path


def replay():
    tests = []
    for i, line in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        tag, *args = json.loads(line)
        title = f"pub fn test_ses_resident_{tag}_{i}() -> bool:"
        if tag == "mount":
            site, uid, addr, want, use = args
            present = str(uid is not None).lower()
            body = [f"let m=ses_resident_mount(site: {site}, present: {present}, id: {uid or 0}, keys: 9)",
                    f"if m.keys!=9 or m.address!={addr}: return false",
                    f"return ses_resident_site(m.address)=={want} and ses_resident_use(m.address)=={use if use is not None else 2**32}"]
        elif tag == "digest":
            prefix, data, expected = args
            body = [f"return ses_resident_digest(prefix: {prefix}, data: b{json.dumps(data)})=={expected}"]
        else:
            raise ValueError(line)
        tests.append(title + "\n\t" + "\n\t".join(body))
    tests.append(Path("oracle/private.lsrk").read_text())
    return "\n\n".join(tests) + "\n"
