"""Check the calls made by each unmodified test. Probe skips in fresh processes."""
from collections import defaultdict
import json
import os
from pathlib import Path
import re
import subprocess

here = Path(__file__).resolve().parent


def instrument():
    code = Path("abi/joined.rs").read_text()
    assert os.environ["K_PIN"][:12] in code.splitlines()[0]
    def probe(m):
        name = m[1]
        return f'''    if super::SKIP.with(|s|s.as_deref()==Some("{name}")) {{
        eprintln!("skipped K {name}");
        return Err(LaserError::ContractViolation);
    }}
{m[0]}
    super::note_call("{name}");'''
    checked, count = re.subn(r"^    let st = unsafe \{ laser_(cs_\w+)\(.*\n    LaserError::from_status\(st\)\?;",probe,code,flags=re.M)
    assert count == len(re.findall(r"^pub fn cs_", code, re.M)) > 0, count
    Path("binding.rs").write_text(checked+"\n"+(here/"trace.rs").read_text())


def passed(log):
    results = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; 0 ignored;",log,re.M)
    assert results and "FAILED" not in log
    return sum(map(int,results))


def audit(executables):
    rows = json.loads(Path("producers.json").read_text())
    calls = defaultdict(set)
    for line in Path("syntax.trace").read_text().splitlines():
        test,fn = line.split("\t")
        calls[test].add(fn)
    # The deep tests spawn unnamed threads with a 2 MiB stack. Run
    # each alone so a single worker cannot cover both declarations.
    for test in rows:
        if test.startswith("declaration_ranges_fit_the_existing_"):
            path = Path(test+".trace")
            result = subprocess.check_output([executables["extents"],"--exact",test],
                env=dict(os.environ,CS_CASES_TRACE=str(path.resolve())),text=True)
            assert passed(result)==1
            calls[test].update(line.split("\t")[1] for line in path.read_text().splitlines())
        if "0" in rows[test]["calls"]:
            assert "cs_lex" in calls[test], test
        if {"1","2"} & rows[test]["calls"].keys():
            assert {"cs_p_file_request","cs_p_session_finish"}<=calls[test], test
        assert calls[test],test
    dependent = Path("dependent.trace").read_text().splitlines()
    assert dependent
    by_function = defaultdict(list)
    for test in rows:
        for name in calls[test]:
            by_function[name].append(test)
    refused = {}
    required = here/"required.json"
    if required.exists():
        for name,test in json.loads(required.read_text()).items():
            assert name in calls[test], ("missing K call",test,name)
    with open("skips.log","w") as out:
        for name, candidates in sorted(by_function.items()):
            ordered = sorted(candidates,key=lambda t:(sum(rows[t]["calls"].values()),t))
            for test in ordered:
                path = rows[test]["file"]
                target = "contract_syntax" if "/src/" in path else "it" if "/it/" in path else Path(path).stem
                trace = Path(name+".negative")
                trace.write_text("")
                proc = subprocess.run([executables[target], "--exact",test,"--nocapture"], text=True,
                    env=dict(os.environ,CS_CASES_SKIP=name,CS_CASES_TRACE=str(trace.resolve())),
                    stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=180)
                out.write(proc.stdout)
                assert "skipped K "+name in proc.stdout and proc.returncode in (0,101), (name,test,proc.returncode,proc.stdout[-400:])
                assert name not in {line.split("\t")[1] for line in trace.read_text().splitlines()}
                if proc.returncode==101:
                    assert "1 failed" in proc.stdout
                    refused[name]=test
                    break
            else:
                raise AssertionError(("skip survived all selected tests", name, ordered))
    Path("skips.json").write_text(json.dumps(refused,indent=2)+"\n")
    Path("calls.json").write_text(json.dumps({t:sorted(calls[t]) for t in rows},indent=2)+"\n")
    return dict(observed_tests=len(rows), functions=len(by_function), refused=len(refused),
                dependent_calls=sorted({s.split("\t")[1] for s in dependent}))
