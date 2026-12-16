"""Check the retained observations and match survivors to explanations."""
import hashlib, os
import csv
import json
import sys
from pathlib import Path


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def fingerprint(path, compiler):
    # Earlier sweeps predate the separately linked manifest backend.
    # Preserve their input file list and digest exactly as recorded.
    vendor = sorted(p for p in Path('vendor').rglob('*') if p.is_file())
    if path.parent==Path('.') or path.stem in {'reflect_table','dxc','diagnostic','pipeline','required','libraries'}:
        vendor = list(map(Path,json.loads(Path('oracle/initial-vendors.json').read_text())))
    files = [path,*vendor]
    if path.parent == Path('owned'):
        if path.stem=='census': files.extend([Path('game.lsrk'),Path('types.lsrk')])
        if path.stem in ('diagnostic','required'): files.append(Path('output.lsrk'))
        files.extend([Path('owned/fields.lsrk'), Path('oracle/owned')/path.name,
                      Path('oracle/owned')/(path.stem+'.vectors'), Path('reflect.lsrk'),
                      Path('oracle/replay.lsrk')])
    else:
        files.extend([Path('oracle/vectors'), Path('oracle/replay.lsrk'), Path('types.lsrk')])
    digest = hashlib.sha256(compiler.encode())
    for file in files:
        digest.update(str(file).encode()+b'\0'+hashlib.sha256(file.read_bytes()).digest())
    return dict(compiler=compiler, sha256=digest.hexdigest())


def counts(directory):
    reasons = {(r["file"], r["line"], r["mutation"])
               for r in rows(Path("mutation-survivors.tsv")) if r["reason"]}
    files = set(Path(".").glob("*.lsrk")) - {Path("types.lsrk")}
    files.update(set(Path('owned').glob('*.lsrk')) - {Path('owned/fields.lsrk')})
    pins = json.loads(Path('oracle/sweep-pins.json').read_text())
    assert set(pins)==set(map(str,files))
    totals = {}
    for path in sorted(files):
        report = directory / (path.stem + ".tsv")
        if path.stem == "coordinate_one" and not report.exists():
            report = directory / "coordinate.tsv"
        data = rows(report)
        # Fewer than 40 candidate changes in the validator formatter.
        assert len(data) == (36 if path.stem=="diagnostic" else 40), report
        lines = path.read_text().splitlines()
        refused = 0
        for row in data:
            assert row["file"] == str(path)
            assert row["source"].strip() == lines[int(row["line"])-1].strip(), row
            if row["result"] == "refused":
                refused += 1
            else:
                assert row["result"] == "SURVIVED", row
                key = (str(path), row["line"], row["was"] + " to " + row["became"])
                assert key in reasons, row
                reasons.remove(key)
        pin=pins[str(path)]
        assert pin==fingerprint(path, pin['compiler']),path
        assert pin['compiler']==os.environ['K_PIN'], (path, 'archived under another compiler')
        totals[str(path)] = dict(**pin, seeded=len(data), refused=refused, explained=len(data)-refused)
    assert not reasons, reasons
    return totals


if __name__ == "__main__":
    print(json.dumps(counts(Path(sys.argv[1])), indent=2))
