"""Seed independent faults, each with a distinct original comparison."""
from pathlib import Path
import json
import re


def exercise(source,body,work,laser,run,native):
    # Mutate separate operations together. Require at least one wrong answer
    # at each named entry. An entry error or invalidation is never a kill.
    changes = {
        'at_canvas_header': ('#define ExactCanvas','#define WrongCanvas'),
        'at_recorded_canvas_commands': ('.fill(.evenOdd)', '.fill(.winding)'),
        'at_recorded_canvas_check_plan': ('without a surface on plan node', 'no surface on plan node'),
        'at_canvas_configuration': ('bits=bits|8','bits=bits|4'),
        'at_canvas_clock': ('exact_canvas_wake(void','wrong_wake(void'),
        'at_canvas_defines': ('FIELD_POLICY','BAD_POLICY'),
        'at_canvas_inputs': ('CAPTURED_CLOCK','CAPTURED_BROKEN'),
        'at_canvas_flags': ('exact_canvas_seek','exact_canvas_sek'),
        'at_canvas_args': ('--manifest-path','--manifest-bad'),
        'at_canvas_archive': ('b"staticlib"', 'b"rlib"'),
        'at_canvas_shim': ('exact-canvas-product','wrong-product'),
        'at_canvas_link': ('exact_host_canvas_session','wrong_canvas_session'),
    }
    for name,(old,new) in changes.items():
        assert source.count(old)==1, (name, old,source.count(old))
        source=source.replace(old,new)
    (work/'negative.lsrk').write_text(source+body)
    args=[laser,'test','negative.lsrk','--json','--pilot-fuel','200000000']
    record=json.loads(run(args,env=native,expected=1))
    assert not record['ok'] and record['failed'] and not record['entry_errors']
    entry,=record['entries']
    assert entry['status']=='complete'
    failed = {t['name'] for t in entry['tests'] if t['status']=='failed'}
    result = {}
    for name,(old,new) in changes.items():
        witnesses=[key for key,case in re.findall(r'pub fn (test_at_canvas_\d+)\(\)(.*?)(?=pub fn|\Z)',body,re.S)
                   if key in failed and name+'(' in case]
        assert witnesses, name
        result[name]=[old,new,witnesses[0]]
    return result
