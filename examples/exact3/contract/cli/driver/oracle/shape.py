from pathlib import Path
import re
from stage import root

def prefix():
    # Select the same exact-plan readers as the bake group's join.
    parts=['from "text.lsrk" import base_validate']
    for module, names in (
            ('types','PlanBytes'),
            ('analysis/common','PA_FULL pa_eq pa_find pa_item'),
            ('analysis/plan','PA_WIDTH pa_count pa_row pa_str'),
            ('analysis/lib','PA_MIDI_SOURCE PA_MIDI_FIELDS PA_MIDI_PORT_FIELDS PA_MIDI_SENT_FIELDS PA_TRANSPORT_SOURCE PA_TRANSPORT_FIELDS'),
            ('analysis/delivery','PA_DELIVERY_SOURCE PA_DELIVERY_FIELDS'),
            ('analysis/viewport','PA_VIEWPORT_SOURCE PA_VIEWPORT_FIELDS'),
            ('page','PLAN_PAGE_SOURCE PLAN_PAGE_FIELDS')):
        text=(root/'vendor/plan'/(module+'.lsrk')).read_text()
        for name in names.split():
            found=re.search(r'^(?:record |(?:pub )?fn |const )'+name+r'\b.*(?:\n\t.*)*',text,re.M)
            assert found,name
            parts.append(found[0])
    for name in ['plan','midi','activities']:
        parts.append((root.parent/'bake'/(name+'.lsrk')).read_text())
    return '\n\n'.join(parts)+'\n'
