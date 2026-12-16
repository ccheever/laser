from pathlib import Path as P
import os, re, shutil

def join(d):
    # In mutation copies the dependency graph stays in the original web tree.
    web=P(os.environ.get('SURFACES_WEB','..')).resolve()
    snap=sorted((web.parent/'base/snapshot').glob('[0-9]*'))[-1]
    for f in sorted(P('vendor/base').glob('*.lsrk')):
        assert f.read_bytes()==(snap/f.name).read_bytes(), f
        print(f.name,snap.name)
        shutil.copy(f,d)
    shutil.copy(web/'types.lsrk',d)
    sanitize=(web/'sanitize/sanitize.lsrk').read_text()
    deps=[(web/'chunks/chunk_policy.lsrk').read_text(),
          sanitize[sanitize.index('fn web_sanitize_append'):sanitize.index('// Preserve malformed input precedence')]]
    paths=[P(line) for line in P('order').read_text().splitlines()]
    assert set(paths)==set(P('.').glob('*.lsrk'))|{P('linked/private.lsrk')}
    sources=[p.read_text() for p in paths]
    imports='''from "types.lsrk" import WebChunkCapabilities, WebSpan, WebStreamingHeadConfig, WebStreamingHeadOutput
from "text.lsrk" import base_validate, base_scalar, base_whitespace, base_compare, base_find, base_encode_scalar
from "ascii.lsrk" import base_ascii_eq
from "json.lsrk" import base_quote
from "number.lsrk" import base_digits
from "codec.lsrk" import base_encode64, base_decode64
from "digest.lsrk" import base_sha256
'''
    return imports+'\n'.join(re.sub('^from .*','',s,flags=re.M) for s in deps+sources)
