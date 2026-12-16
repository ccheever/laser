from replay import lit
from vectors_verify import field,word
import json


def replay(oracle):
    tests=[(oracle/'provider_commit_edges.lsrk').read_text()]
    for step,(doc,text) in enumerate(map(json.loads,(oracle/'catalog.jsonl').read_text().splitlines()),7):
        payload=word(0)+field(doc)+field(text)
        tests.append(f'''pub fn test_xcli_provider_catalog_{step}() -> bool:
	return xcli_provider_check(step: {step},payload: {lit(payload)},second: {8+len(doc.encode())},warn: 0)
''')
    return '\n'.join(tests)
