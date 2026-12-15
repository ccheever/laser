"""Stage same-crate dependencies in their production order, as the lead join does."""
import shutil
from pathlib import Path

def stage(parent,work):
    for f in ['sanitize/sanitize.lsrk','sanitize/vendor/contract/url.lsrk','sanitize/vendor/contract/shared.lsrk']:
        shutil.copyfile(parent/f,work/Path(f).name)
    shutil.copyfile(parent/'routing/bytes.lsrk',work/'routing_bytes.lsrk')
    policy=(parent/'chunks/chunk_policy.lsrk').read_text()
    (work/'chunk_policy.lsrk').write_text('''from "types.lsrk" import WebChunkCapabilities
from "text.lsrk" import base_validate, base_compare
from "digest.lsrk" import base_sha256
from "codec.lsrk" import base_decode64, base_encode64
'''+policy)
    (work/'cold.lsrk').write_text('\n'.join((parent/'regions'/(file+'.lsrk')).read_text()
        for file in ['bytes','cold','loader','templates']).replace('from "routing_bytes.lsrk" import web_routing_select','').replace('base_digits, base_display','base_digits'))
