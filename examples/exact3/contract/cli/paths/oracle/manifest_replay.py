from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(s))+'"'


out = [Path('manifest_test.in').read_text()]
for i,line in enumerate(Path('manifest.tsv').read_text().splitlines()):
    mode,raw,query,status,answer,aux,flag=['' if x=='-' else x for x in line.split('\t')]
    out.extend([f'pub fn test_cli_manifest_{i}() -> bool:', '\tfacets no_gc, fuel',
                f'\treturn cli_manifest_match(mode: {mode}, raw: {literal(raw)}, query: {literal(query)}, root: b"/w/root", status: {status}, answer: {literal(answer)}, field: {literal(aux)}, named: {flag})',''])
Path('manifest_test.lsrk').write_text('\n'.join(out)+'\n')
