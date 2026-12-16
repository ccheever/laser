from pathlib import Path
import re


def crypto():
    # Retain vendor sources verbatim on disk. Normalize indentation and
    # bind the std UTF-8 call to the snapshot implementation at join time.
    body=Path("vendor/base/digest.lsrk").read_text()
    for name in ["stream","uuid"]:
        s = Path("vendor/data/crypto",name+".lsrk").read_text()
        s = s.replace("validate_utf8_range(bytes: label, start: 0, end: label.len)",
                      "(base_validate(label)==as_u64(label.len))")
        body += re.sub('(?m)^(  )+', lambda m: '\t'*(len(m[0])//2), s)
    return re.sub('(?m)^(  )+', lambda m: "\t"*(len(m[0])//2), body)


def origins():
    root=Path("vendor/grants")
    files=["types","text","local","vocabulary","ucd","unicode","origin"]
    definitions=''.join((root/(name+".lsrk")).read_text() for name in files)
    digits=next(s for s in (root/"sha256.lsrk").read_text().splitlines() if s.startswith("const gr_HEX:"))
    render=(root/"codec.lsrk").read_text().split("fn gr_quad(")[0]
    return digits+'\n'+render+definitions

def base_snapshot():
    snapshots=Path("../../base/snapshot")
    latest=max(p for p in snapshots.iterdir() if p.name.isdigit())
    label=Path("vendor/base/SNAPSHOT").read_text().strip()
    if label != latest.name:
        raise ValueError(f"vendor/base/SNAPSHOT names {label}, expected {latest.name}")
    checked={}
    for path in sorted(Path("vendor/base").rglob("*.lsrk")):
        source=latest/path.relative_to("vendor/base")
        if path.read_bytes()!=source.read_bytes():
            raise ValueError(f"{path} differs from {source}")
        print(f"{path} matches snapshot {latest.name}",flush=True)
        checked[str(path)]=latest.name
    assert checked
    return checked


def methods():
    # Project the same three unmodified grants definitions for a small
    # isolated replay. The integrated join already includes all three.
    body=origins()
    return ''.join(re.search(r'^(?:pub )?fn '+name+r'\(.*?\n(?=\n|$|(?:pub )?fn )',body,re.S|re.M)[0]
                   for name in ("gr_lower","gr_ci","gr_method"))
