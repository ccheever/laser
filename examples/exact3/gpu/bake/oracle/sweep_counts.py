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
    # Bind the commands and their real inputs, including joined helpers.
    # pre_audit_sha256 is retained separately on unchanged observations.
    files = [path, Path('oracle/sweeps.sh')]
    if path.stem in ('coordinate_one', 'streaming'):
        files.extend(map(Path, ['coordinate_one.lsrk', 'owned/streaming.lsrk',
            'oracle/coordinate_stage.py', 'oracle/owned_cases.py', 'oracle/replay.lsrk',
            'oracle/vectors', 'oracle/owned/streaming.lsrk', 'oracle/owned/streaming.vectors']))
    else:
        files.extend(Path('vendor').rglob('*'))
        files.extend(map(Path, ['order','types.lsrk','owned/fields.lsrk','oracle/replay.lsrk',
            'oracle/join.py','oracle/replay.py','oracle/mutate.sh','oracle/owned_cases.py']))
        if path.parent == Path('owned'):
            files.extend([Path('oracle/owned-mutate.sh'), Path('oracle/owned')/path.name,
                Path('oracle/owned')/(path.stem+'.vectors'), Path('reflect.lsrk')])
            if path.stem=='census': files.append(Path('game.lsrk'))
            if path.stem in ('diagnostic','required'): files.append(Path('output.lsrk'))
        else:
            files.append(Path('oracle/vectors'))
            if path.stem == 'sampling': files.append(Path('oracle/sample-mutation.sh'))
            if path.stem == 'output': files.append(Path('oracle/output-mutation.sh'))
    digest = hashlib.sha256(compiler.encode())
    for file in sorted(set(files)):
        if file.is_dir(): continue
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
        expected=fingerprint(path, pin['compiler'])
        assert pin['sha256']==expected['sha256'],path
        assert pin['compiler']==os.environ['K_PIN'], (path, 'archived under another compiler')
        totals[str(path)] = dict(**pin, seeded=len(data), refused=refused, explained=len(data)-refused)
    assert not reasons, reasons
    return totals


if __name__ == "__main__":
    print(json.dumps(counts(Path(sys.argv[1])), indent=2))
