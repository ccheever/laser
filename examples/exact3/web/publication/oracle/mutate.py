"""Run in kmutate's scratch copy. Check only the affected leaf and its dependencies."""
import json,os,subprocess,sys
from pathlib import Path
from stage import prepare
import vectors
work=Path(os.environ['TMPDIR'])
unit=sys.argv[1]
if unit=='tag':
    import tag_test
    sys.exit()
src=work/'mutant.lsrk'
if unit in ('script','fragment'):
    prepare(work)
    s=Path('script.lsrk').read_text()
    if unit=='fragment':
        s='from "sanitize.lsrk" import web_escape_inline_style\n'+s
        s+=Path('fragment.lsrk').read_text().split('\n',2)[-1]
    cases=vectors.tests({}).split('pub fn test_web_publication_invalid')[0]
    for test in cases.split('pub fn ')[1:]:
        if ('web_fragment_document' in test)==(unit=='fragment'):
            s+='\npub fn '+test
else:
    s=prepare(work)
    if unit=='bundle': s+=vectors.bundle_tests({})
    else: s+=Path('oracle/policy.lsrk').read_text()
src.write_text(s)
r=json.loads(subprocess.check_output([os.environ['LASER'],'test',src,'--json']))
assert r['ok'] and r['passed']>0
