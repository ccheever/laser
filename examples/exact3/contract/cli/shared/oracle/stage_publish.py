"""Use the publishing group's plan driver and slot validator without a second copy."""
import re

def stage_publish(cli, work):
    publish=cli/'publish'
    view=(publish/'json_view.lsrk').read_text()
    match,=re.findall(r'^fn cli_pub_match_at\b.*(?:\n\t.*)*',view,re.M)
    source=(publish/'publication.lsrk').read_text()
    end=source.index('@export_abi\npub fn cli_publish_owned(')
    (work/'publication_steps.lsrk').write_text(match+'\n\n'+source[:end])
