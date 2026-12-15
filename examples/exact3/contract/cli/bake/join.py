"""Join only the borrowed plan readers, codecs and constants we use."""
from pathlib import Path
import re
root = Path(__file__).resolve().parent
def read(name):
    return (root/(name+'.lsrk')).read_text()
def select(name, names):
    text = read('vendor/analysis/'+name)
    for n in names.split():
        m = re.search(r'^(?:record |fn |const )'+n+r'\b.*(?:\n\t.*)*', text, re.M)
        assert m,n
        print(m[0],end='\n\n')
print('from "text.lsrk" import base_validate')
select('types','PlanBytes')
select('common','PA_FULL pa_eq pa_find pa_item')
select('plan','PA_WIDTH pa_count pa_row pa_str')
select('lib','PA_MIDI_SOURCE PA_MIDI_FIELDS PA_MIDI_PORT_FIELDS PA_MIDI_SENT_FIELDS')
select('layout','PLAN_CODE_LAYOUT')
select('decode','plan_code_width')
for name in (root/'order').read_text().split():
    print(read(name))
