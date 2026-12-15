"""Require output parity and a completed native K call at each public seam."""
import os
from pathlib import Path
import subprocess

s=Path(os.environ['EA_BUILD'])
examples=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples'
answers=(s/'answers').read_bytes().splitlines(keepends=True)
def pick(*prefix):
    return b''.join(line for line in answers if line.split()[0] in prefix)

def check(example, expected, methods, mode=None, stdin=b''):
    names={'ea_'+name for name in methods.split()}
    def run(skip):
        env=dict(os.environ,EA_TRACE='1',EA_SKIP_K=skip)
        if mode: env[mode]='1'
        p=subprocess.run([examples/example],env=env,input=stdin,capture_output=True,timeout=30)
        log=p.stderr.decode().splitlines()
        returned={line.split()[-1] for line in log if line.startswith('returned from K ')}
        ok=p.returncode==0 and p.stdout==expected and returned==names
        if skip:
            assert 'bypassed '+skip in log and skip not in returned and not ok,skip
        elif not ok:
            (s/(example+'.observed')).write_bytes(p.stdout)
            raise AssertionError((mode or example,names-returned,returned-names,p.returncode,log[-6:]))
        return p.returncode!=0 or p.stdout!=expected
    run('')
    changed=sum(run(k) for k in sorted(names))
    print('checked',mode or example,len(names),'bypasses refused',changed,'changed output or status')

check('ea_calls',pick(b'collection',b'collection_id',b'reason',b'origin'),
      'collection_id collection_kind page_message origin_detail')
check('ea_wire',pick(b'image_read'),'field_count field_name field_index seen_field fields_complete','EA_IMAGE_ONLY')
check('ea_wire',pick(b'draw_wire'),'field_count field_name field_index seen_field fields_complete failure_shape','EA_DRAW_ONLY')
check('ea_wire',pick(b'image_read',b'draw_wire'),
      'field_count field_name field_index seen_field fields_complete failure_shape encode_image image_request',
      stdin=(s/'batches').read_bytes())
check('ea_probe',(s/'probe.stock').read_bytes(),"""
    ack_words arrival_equal arrival_ms canvas_check capture_fields capture_policy checked_reading
    compare_step current_observation default_method default_value draw_field draw_step fence firing_request
    issue_words lookup_edges lookup_segment mint_step observation_text observe owner_status sample_status
    scene_generation scroll stamp_equal stamp_valid ticket_request valid_segment view_default view_message view_project""")
