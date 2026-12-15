"""Replay the affected vector suite in a kmutate working copy."""
import os,sys,re,subprocess,tempfile
from pathlib import Path
family=sys.argv[1]
common=['types','parse','vendor/base/text','vendor/base/radix','lex']
modules,functions={
  'lex':([],['st_lex_vectors','test_st_short_lex','test_st_lex_boundaries']),
  'grammar':(['grammar'],['st_grammar_vectors','test_st_grammar_limits','test_st_span','test_st_equal_windows']),
  'near':(['near'],['st_near_vectors','test_st_near_boundary']),
  'paths':(['grammar','edit'],['st_paths','test_path_short','test_st_equal_windows'])
}[family]
unit='\n'.join(Path(m+'.lsrk').read_text() for m in common+modules)
for path in ['oracle/replay.lsrk','oracle/transport.lsrk']:
    for match in re.finditer(r'^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)', Path(path).read_text(),re.M|re.S):
        if match[1] in functions:
            unit+='\n'+match[0]
            functions.remove(match[1])
assert not functions,functions
data=bytes.fromhex(Path('oracle/'+family+'.hex').read_text())
literal=''.join('\\x%02x'%b for b in data)
entry='st_paths' if family=='paths' else 'st_'+family+'_vectors'
unit+=f'\npub fn test_sample() -> u32:\n\tfacets no_gc, fuel\n\treturn {entry}(b"{literal}")\n'
env=dict(os.environ)
if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
with tempfile.TemporaryDirectory(dir=env['CARGO_TARGET_DIR']) as work:
    Path(work,'sample.lsrk').write_text(unit)
    sys.exit(subprocess.call([env['LASER'],'test','sample.lsrk','--pilot-fuel','100000000','--json'],env=env,cwd=work))
