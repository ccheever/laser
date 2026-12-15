"""Replay the affected vector suite in a kmutate working copy."""
import os,sys,re,subprocess,tempfile
from pathlib import Path
family=sys.argv[1]
common=['types','parse','vendor/base/text','vendor/base/radix','lex']
modules,functions={
  'lex':([],['st_lex_vectors','test_st_short_lex','test_st_lex_boundaries']),
  'grammar':(['grammar'],['st_grammar_vectors','test_st_grammar_limits','test_st_span','test_st_equal_windows']),
  'near':(['near'],['st_near_vectors','test_st_near_boundary']),
  'edits':(['grammar','edit'],['st_paths','test_path_short','st_edits','st_reasons','test_st_edit_protocol','test_st_tuning','test_st_edit_windows']),
  'panel':(['grammar','edit','resident','vendor/base/codec','development'],['st_panel_vectors','test_st_admission','test_st_command_buffer','test_st_topic']),
  'projection':(['grammar','edit','resident','vendor/base/codec','development','inspect'],['st_projection_vectors','test_st_view']),
  'paths':(['grammar','edit'],['st_paths','test_path_short','test_st_equal_windows'])
}[family]
unit='\n'.join(Path(m+'.lsrk').read_text() for m in common+modules)
for path in ['oracle/replay.lsrk','oracle/transport.lsrk']:
    for match in re.finditer(r'^(?:pub )?fn (\w+).*?(?=^(?:pub )?fn |\Z)', Path(path).read_text(),re.M|re.S):
        if match[1] in functions:
            unit+='\n'+match[0]
            functions.remove(match[1])
assert not functions,functions
for suite in (['paths','edits','reasons'] if family=='edits' else [family]):
    data=bytes.fromhex(Path('oracle/'+suite+'.hex').read_text())
    literal=''.join('\\x%02x'%b for b in data)
    entry='st_'+suite+('' if suite in ('paths','edits','reasons') else '_vectors')
    unit+=f'\npub fn test_sample_{suite}() -> u32:\n\tfacets no_gc, fuel\n\treturn {entry}(b"{literal}")\n'
env=dict(os.environ)
if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
with tempfile.TemporaryDirectory(dir=env['CARGO_TARGET_DIR']) as work:
    Path(work,'sample.lsrk').write_text(unit)
    sys.exit(subprocess.call([env['LASER'],'test','sample.lsrk','--pilot-fuel','100000000','--json'],env=env,cwd=work))
