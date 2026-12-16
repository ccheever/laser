"""Check the recorded kmutate inputs without replaying unchanged faults."""
import sys
from assemble import here, scratch
from refusals import digest, environment
import json


def inline(tmp):
    rows = [r for r in (here/"mutation-sample.tsv").read_bytes().splitlines(keepends=True)
            if r.startswith(b"flow/inline.lsrk\t")]
    assert len(rows) == 12 and all(b"\trefused\t" in r for r in rows)
    return dict(sample=digest(b"".join(rows)), faults=len(rows),
                source=digest((here/"flow/inline.lsrk").read_bytes()),
                command=digest((here/"oracle/mutate.py").read_bytes()),
                suite=digest((tmp/"flow/inline_cases.lsrk").read_bytes()),
                vectors=digest((tmp/"flow/inline.bin").read_bytes()))


def validate(env, tmp, update=False):
    path = here/"sample-inputs.json"
    now = dict(inputs=env, inline=inline(tmp))
    if update:
        raw = tmp/"fault_checks/flow/inline"
        source = here/"flow/inline.lsrk"
        assert (raw/"root/inline.lsrk").read_bytes() == source.read_bytes()
        assert (raw/"records/inline.bin").read_bytes() == (tmp/"flow/inline.bin").read_bytes()
        suite = (raw/"before").read_text()+source.read_text().strip()+(raw/"after").read_text()
        assert suite == (tmp/"flow/inline_cases.lsrk").read_text()
        rows = ["flow/"+"\t".join(r.split("\t")[:7])
                for r in (raw/"results.tsv").read_text().splitlines()[1:]]
        assert rows == [r for r in (here/"mutation-sample.tsv").read_text().splitlines()
                        if r.startswith("flow/inline.lsrk\t")]
        path.write_text(json.dumps(now, indent=2)+"\n")
    record = json.loads(path.read_text())
    if record != now:
        raise SystemExit("Stale flow/inline sample. Rerun oracle/mutate.py 12 flow/inline, "
                         "update mutation-sample.tsv and run oracle/sample_check.py --record.")
    print("Verified flow/inline sample", record["inline"]["faults"])


if __name__ == "__main__":
    from run import compiler_pin, rust_pin
    validate(environment(compiler_pin(), rust_pin, here), scratch, sys.argv[1:] == ["--record"])
