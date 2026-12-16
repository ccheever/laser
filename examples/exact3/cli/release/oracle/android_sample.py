"""Run all recorded Android requests against the isolated Wasm controller."""
from pathlib import Path
import json,os,shutil,subprocess,sys,tempfile
sys.path.insert(0,'oracle')
import vectors_android

def declaration(path,name):
    text=Path(path).read_text()
    i=text.index('fn '+name+'(')
    return text[i:text.index('\n\n',i)]+'\n'

oracle=Path('release/oracle')
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
    w=Path(temp)
    for src in Path('vendor/base').glob('*.lsrk'):shutil.copy(src,w)
    shutil.copy('catalog/vendor/base/digest.lsrk',w)
    shutil.copy('shared/android_staging.lsrk',w)
    body='from "json.lsrk" import base_quote\nfrom "digest.lsrk" import base_sha256\nfrom "radix.lsrk" import base_hex_digit\n'
    body+=Path('release/android.lsrk').read_text()+'\n'
    body+=declaration('manual/words.lsrk','xcli_copy')
    body+=declaration('parse/line.lsrk','xcli_p_set')
    for name in ('xcli_p_u','xcli_p_b','xcli_p_s','xcli_p_close'):
        body+=declaration('parse/output.lsrk',name)
    body+=declaration('catalog/version.lsrk','xcli_c_quoted')
    body+=declaration('release/vendor/storage/marker.lsrk','xtc_cache_digest')
    (w/'manual.lsrk').write_text(body)
    vectors_android.wasm(oracle,w)
    js=(oracle/'wasm.mjs').read_text()
    js=js[:js.index('for (const [kind,s,answer]')]+js[js.index('for (const [op,flags,raw,dest,mode'):].split('// End Android requests')[0]
    (w/'android.mjs').write_text(js+'\nconsole.log(calls)\n')
    args=[os.environ['LASER'],'build','manual.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ['begin','reply','packet']:
        args+=['--wasm-export','laser_xcli_android_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','android.mjs'],cwd=w,check=True)
