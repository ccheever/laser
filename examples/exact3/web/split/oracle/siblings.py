"""Stage same-crate dependencies in their production order, as the lead join does."""
import re, shutil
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
    # Publish uses only three private helpers from stream and template.
    # Preserve these bodies verbatim in the isolated provider module.
    surfaces=parent/'surfaces'
    providers=['from "types.lsrk" import WebSpan', (surfaces/'publish.lsrk').read_text()]
    for file,name in [('stream','row'),('stream','rows'),('template','put')]:
        text=(surfaces/(file+'.lsrk')).read_text()
        i=text.index('fn web_surfaces_'+name+'(')
        # A blank line inside a helper does not end its body.
        end=re.search(r'^\S',text[text.index('\n',i)+1:],re.M)
        j=text.index('\n',i)+1+end.start() if end else len(text)
        providers.append(text[i:j].rstrip())
    (work/'surface.lsrk').write_text('\n'.join(providers)+'\n')
    # Use the pages owner's exact build flag and @static predicate.
    pages=parent/'pages'
    owner=(pages/'static_pages.lsrk').read_text()
    common=(pages/'common.lsrk').read_text()
    def definition(text,signature):
        i=text.index(signature)
        j=text.index('\n',text.index('fn ',i))+1
        end=re.search(r'^\S',text[j:],re.M)
        return text[i:j+end.start() if end else len(text)].rstrip()+'\n'
    (work/'static_pages.lsrk').write_text(definition(common,'fn web_pages_eq(')+
        definition(owner,'@export_abi\npub fn web_pages_static('))
    shutil.copyfile(parent/'shared/file_map.lsrk',work/'file_map.lsrk')
    shutil.copyfile(parent/'shared/plan_view.lsrk',work/'plan_view.lsrk')
    plan=parent/'facts/vendor/plan'
    # Only the word reader is needed by the decoder. The unrelated UTF-8
    # and string readers require the full facts join for their no_alloc proof.
    reader=(plan/'reader.lsrk').read_text()
    reader=reader[reader.index('fn plan_reader_new('):reader.index('fn plan_reader_str(')]
    (work/'plan_decode.lsrk').write_text('\n'.join([ (plan/'types.lsrk').read_text(), reader,
        (plan/'code/layout.lsrk').read_text(), (plan/'code/decode.lsrk').read_text() ]))
