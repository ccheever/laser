"""Reassemble just the strings and JSON dependencies for a fault."""
from pathlib import Path
import os,json,sys
import native
def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s.encode())+'"'

if sys.argv[1]=='fast':
    paths=['tree','patterns','messages','strings']
    imports=[]
    body=[]
    for name in paths:
        s=Path(name+'.lsrk').read_text()
        s=s.replace(', base_whitespace, base_control, base_find, base_validate','')
        if name=='patterns':
            s=s[s.index('fn cli_ms_locale'):s.index('fn cli_ms_unicode')]
        for line in s.splitlines():
            (imports if line.startswith('from ') else body).append(line)
        body.append('')
    Path('entries.lsrk').write_text('\n'.join(imports+body)+'''
pub fn cli_tables_probe(s: Slice[u8], edit b: Slice[u8], edit d: Slice[u8]) -> i64:
	facets no_gc, fuel
	var t: Arena[CliMfNode]=arena_new(0)
	let parsed=cli_mf_parse(s:, edit t:, edit b:, edit d:)
	if parsed!=0: return parsed
	let n=cli_strings_load_with_manifest(t:, b:, structured: false, edit d:)
	if n==CLI_MF_FULL: return -1
	return as_i64(n)
''')
    tests=Path('table_test.lsrk').read_text().replace('1024','8192')
    tests=tests.replace('import cli_manifest_tables','import cli_manifest_tables, cli_tables_probe')
    helper=tests[tests.index('fn tables_case'):tests.index('pub fn test_cli_table_order')]
    tests+='\n'+helper.replace('tables_case','table_text').replace('cli_manifest_tables','cli_tables_probe').replace('1024','8192')
    for i,line in enumerate(Path('entries.tsv').read_text().split('\n')):
        if not line.startswith(('24:','31:')):continue
        op,s,want=line.split('\t')
        method='table_text' if op.startswith('24:') else 'tables_case'
        tests+=f'pub fn test_cli_table_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {method}(s: {lit(s)}, wanted: {lit(json.loads(want))})\n'
    Path('strings_test.lsrk').write_text(tests)
    os.execv(sys.executable,[sys.executable,'fast.py','strings'])
else:
    native.native()
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test','table_test.lsrk','--native-timeout-ms','3600000'])
