"""Exercise the actual imported policy and the unmodified macOS provider."""
import json,os,shutil,subprocess,tempfile
from pathlib import Path

oracle=Path('admission/oracle')
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
    w=Path(temp)
    shutil.copy('vendor/base/text.lsrk',w)
    shutil.copy('shared/admission_guidance.lsrk',w)
    code=Path('admission/guidance.lsrk').read_text()
    code=code.replace('import base_find','import base_find, base_validate')
    for unit in ('bytes','admit'):
        code+='\n'+Path('admission/vendor/macos',unit+'.lsrk').read_text()
    (w/'manual.lsrk').write_text(code)
    cases=[json.loads(x) for x in (oracle/'guidance.jsonl').read_bytes().splitlines()]
    (w/'guidance.json').write_text(json.dumps(cases))
    js=(oracle/'wasm.mjs').read_text()
    prefix=js[:js.index('const [rows,traces]')]+js[js.index('const base='):js.index('function call(rc)')]
    prefix+=js[js.index('function call(rc)'):].split('\n}',1)[0]+'\n}\n'
    suffix=js[js.index('for(const [text,preview,hint]'):js.index('console.log(calls+await contextCalls())')]
    (w/'guide.mjs').write_text(prefix+suffix+'\nconsole.log(calls)\n')
    args=[os.environ['LASER'],'build','manual.lsrk','--release','--lean','--target=wasm32',
          '--wasm-export','laser_xcli_platform_guidance','--json']
    report=json.loads(subprocess.check_output(args,cwd=w))
    assert report['ok'] and report['verification_mode']=='lean4'
    subprocess.run(['node','guide.mjs'],cwd=w,check=True)
