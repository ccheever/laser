from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(s))+'"'


out = [Path('policy_test.in').read_text()]
for i,line in enumerate(Path('policy.tsv').read_text().splitlines()):
    item, *data = ['' if x=='-' else x for x in line.split('\t')]
    out.extend([f'pub fn test_cli_policy_{i}() -> bool:', '\tfacets no_gc, fuel'])
    if item=='lexical':
        raw,answer=map(literal,data)
        out.append(f'\treturn cli_match_lexical(raw: {raw}, answer: {answer})')
    else:
        root,raw,ok,answer,status,norm,scrub=data
        parsed=len(answer)//2 if ok=='1' else -10-len(answer)//2
        n={'0':-4,'1':len(norm)//2,'2':-3}[status]
        out.append(f'\treturn cli_match_policy(root: {literal(root)}, raw: {literal(raw)}, parsed: {parsed}, answer: {literal(answer)}, norm: {n}, normalized: {literal(norm)}, scrub: {literal(scrub)})')
    out.append('')
Path('workspace_policy_test.lsrk').write_text('\n'.join(out)+'\n')
