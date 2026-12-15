from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(s))+'"'


out = [Path('exports_test.in').read_text()]
for i,line in enumerate(Path('exports.tsv').read_text().splitlines()):
    mode,raw,query,tag,answer=['' if x=='-' else x for x in line.split('\t')]
    n=len(answer)//2
    status={'0':-3,'1':n,'2':-10-n}[tag]
    out.extend([f'pub fn test_cli_json_{i}() -> bool:', '\tfacets no_gc, fuel',
                f'\treturn cli_json_match(mode: {mode}, raw: {literal(raw)}, query: {literal(query)}, status: {status}, answer: {literal(answer)})',''])
Path('exports_test.lsrk').write_text('\n'.join(out)+'\n')
