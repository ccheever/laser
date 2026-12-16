import json
from pathlib import Path


def replay():
    tests=[]
    for i,line in enumerate(Path("oracle/vectors.jsonl").read_text().splitlines()):
        op,*a=json.loads(line)
        if op=="time":
            now,kind,v,ms,expected=a
            body=f"ses_cli_clock_time(now: {now}, kind: {kind}, verdict: {v}, ms: {ms})=={expected}"
        else:
            raise ValueError(op)
        tests.append(f"pub fn test_ses_cli_{op}_{i}() -> bool:\n\treturn {body}\n")
    return "\n".join(tests)
