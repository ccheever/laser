"""Check the lead's vendored base by content, including nested modules."""
from pathlib import Path


def check():
    cli = Path(__file__).resolve().parents[2]
    base = cli / "vendor/base"
    published = sorted((p for p in (cli / "../../base/snapshot").iterdir()
                        if p.is_dir() and p.name.isdigit()), key=lambda p: int(p.name))
    newest = published[-1]
    checked = {}
    for path in sorted(base.rglob("*.lsrk")):
        relative = path.relative_to(base)
        data = path.read_bytes()
        matches = [p.name for p in published if (p/relative).is_file() and (p/relative).read_bytes() == data]
        print("vendor/base/"+relative.as_posix(), "matches", ",".join(matches) or "none")
        checked[relative.as_posix()] = matches
    missing = [k for k, matches in checked.items() if newest.name not in matches]
    if not checked or missing:
        raise SystemExit(f"base snapshot {newest.name}, mismatches {missing}")
    return {"snapshot": newest.name, "matches": checked}


if __name__ == "__main__":
    check()
