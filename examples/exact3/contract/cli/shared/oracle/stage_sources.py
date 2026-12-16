"""Use the Forma emit group's source selection for the directory walk."""
import re

def stage_sources(cli, work):
    src=cli/'forma_emit'
    data=(src/'css.lsrk').read_text()+'\n'+(src/'sources.lsrk').read_text()
    bodies=[]
    for fn in ['cli_fe_lower','cli_fe_like','cli_fe_source_step']:
        body,=re.findall(r'^(?:pub )?fn '+fn+r'\b.*(?:\n\t.*)*',data,re.M)
        bodies.append(body)
    (work/'source_steps.lsrk').write_text('\n\n'.join(bodies)+'\n')
