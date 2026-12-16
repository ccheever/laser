"""Run in kmutate's scratch copy. Keep the affected leaf and its dependencies."""
import json,os,subprocess,sys
from pathlib import Path
from test_report import complete
from stage import prepare
import vectors,policy,identity
work=Path(os.environ['TMPDIR'])
unit=sys.argv[1]
if unit=='tag' and len(sys.argv)==2:
    import tag_test
    sys.exit()
src=work/'mutant.lsrk'
whole=prepare(work)
def read(path):
    return Path(path).read_text()
def subset(text,match):
    return ''.join('\npub fn '+t for t in text.split('pub fn ')[1:] if match in t)
script=read('script.lsrk')
helpers=script[script.index('fn web_publication_put'):script.index('fn web_publication_trim')]
priv=read('oracle/policy.lsrk')
if unit in ('script','fragment'):
    s=script
    if unit=='fragment':
        s='from "sanitize.lsrk" import web_escape_inline_style\n'+s
        s+=read('fragment.lsrk').split('\n',2)[-1]
        s+=subset(vectors.tests({}),'web_fragment_document')
    else:
        s+=subset(vectors.tests({}).split('pub fn test_web_publication_invalid')[0],'web_publication_script')+read('oracle/no_copy.lsrk')
elif unit=='files':
    s='from "number.lsrk" import base_digits\n'+read('files.lsrk')
    s+=script[script.index('fn web_publication_push'):script.index('fn web_publication_trim')]
    diagnostics=read('diagnostics.lsrk')
    s+=diagnostics[diagnostics.index('fn web_publication_number'):diagnostics.index('@export_abi')]
    s+=read('oracle/files.lsrk')
elif unit=='sheet':
    s=read('sheet.lsrk')+helpers+read('oracle/sheet.lsrk')
elif unit=='refusal':
    import refusal
    s=read('refusal.lsrk')+refusal.tests({})
elif unit=='effects':
    s=read('effects.lsrk')+read('oracle/effects.lsrk')
elif unit=='identity':
    s=read('identity.lsrk')+script[script.index('fn web_publication_push'):script.index('fn web_publication_put')]
    s+=identity.tests({})+read('oracle/identity_bad.lsrk')
elif unit=='handoff':
    s=whole+priv.split('pub fn test_web_publication_retry')[0]+read('oracle/handoff.lsrk')
elif unit=='bundle':
    s=whole+vectors.bundle_tests({})+subset(read('oracle/misuse.lsrk'),'module_invalid')
elif unit in ('admission','entry'):
    s=read('admission.lsrk')+helpers+read('vendor/plan/debug.lsrk')+read('tag.lsrk')
    s=read('entry.lsrk').split('\n')[0]+'\n'+s+read('entry.lsrk').split('\n',1)[1]
    s+=subset(vectors.entries({}),'web_publication_embed_usage')
    s+=priv.split('pub fn test_web_publication_diagnostics')[0]
    s+=subset(vectors.entries({}),'web_publication_finish')
elif unit=='preparation':
    s=read('preparation.lsrk')+helpers+subset(priv,'test_web_publication_precedence')
    s+=read('entry.lsrk').split('@export_abi\n')[1].split('fn web_publication_retry')[0]
    s+=policy.tests({})
elif unit=='diagnostics':
    s=read('diagnostics.lsrk')+helpers+read('tag.lsrk')
    s+=subset(priv,'test_web_publication_diagnostics')+subset(vectors.entries({}),'web_publication_summary')
    s+=read('oracle/diagnostics.lsrk')
else:
    raise ValueError(unit)
if len(sys.argv)>2:
    before,after=sys.argv[2:4]
    assert s.count(before)==1
    s=s.replace(before,after)
if os.getenv('PUBLICATION_FAST'):
    import fast
    fast.run(src,s)
    sys.exit()
src.write_text(s)
p=subprocess.run([os.environ['LASER'],'test',src,'--json'],stdout=subprocess.PIPE,text=True)
r=json.loads(p.stdout)
complete(r,src)
if len(sys.argv)>2:
    assert p.returncode and not r['ok'] and r['failed']>0, r
else:
    assert p.returncode==0 and r['ok'] and r['passed']>0, r
print(r['passed'],r['failed'])
