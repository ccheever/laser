"""Require output parity and a completed native K call at each public seam."""
import os
import re
from pathlib import Path
import subprocess

s=Path(os.environ['EA_BUILD'])
examples=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples'
answers=(s/'answers').read_bytes().splitlines(keepends=True)
def pick(*prefix):
    return b''.join(line for line in answers if line.split()[0] in prefix)

required=set()

def check(example, expected, methods, mode=None, stdin=b''):
    names={'ea_'+name for name in methods.split()}
    required.update(names)
    def run(skip="",poison=""):
        env=dict(os.environ,EA_TRACE='1',EA_SKIP_K=skip,EA_POISON_K=poison)
        if mode: env[mode]='1'
        p=subprocess.run([examples/example],env=env,input=stdin,capture_output=True,timeout=90)
        log=p.stderr.decode().splitlines()
        returned={line.split()[-1] for line in log if line.startswith('returned from K ')}
        ok=p.returncode==0 and p.stdout==expected and returned==names
        if poison:
            assert poison in returned and 'replaced answer from K '+poison in log,poison
            # Deliberately ignore tracing when deciding if a post-call
            # replacement was detected. The public result has to change.
            if p.returncode==0 and p.stdout==expected:
                raise AssertionError((mode or example,'public result ignored K answer',poison))
            print('post-call replacement refused',mode or example,poison,flush=True)
        elif skip:
            assert 'bypassed '+skip in log and skip not in returned and not ok,skip
        elif not ok:
            (s/(example+'.observed')).write_bytes(p.stdout)
            raise AssertionError((mode or example,names-returned,returned-names,p.returncode,log[-6:]))
        return p.returncode!=0 or p.stdout!=expected
    run('')
    changed=sum(run(k) for k in sorted(names))
    for k in sorted(names): run(poison=k)
    print('checked',mode or example,len(names),'bypasses refused',changed,'changed output or status')

check('ea_calls',pick(b'collection',b'collection_id',b'reason',b'origin'),
      'collection_id collection_kind page_message origin_detail')
check('ea_wire',pick(b'image_read'),'field_count field_name field_index seen_field fields_complete missing_field','EA_IMAGE_ONLY')
check('ea_wire',pick(b'draw_wire'),'field_count field_name field_index seen_field fields_complete missing_field failure_shape','EA_DRAW_ONLY')
check('ea_wire',pick(b'image_read',b'draw_wire'),
      'field_count field_name field_index seen_field fields_complete missing_field failure_shape encode_image image_request image_sizes',
      stdin=(s/'batches').read_bytes())
check('ea_probe',(s/'probe.stock').read_bytes(),"""
    clock_field clock_finish clock_emit field_index ack_words arrival_equal arrival_ms canvas_check capture_fields capture_policy checked_reading
    compare_step current_observation default_method default_value draw_field reserve fence firing_request
    issue_words lookup_edges lookup_segment mint_step mint_locked observation_text observe owner_status sample_status
    scene_generation scroll stamp_equal stamp_valid ticket_request valid_segment view_default view_message view_project""")

check('ea_extra',(s/'extra.stock').read_bytes(),"""
    arrival_read arrival_write stamp_read stamp_write decode_image encode_image
    box_read box_wire list_read list_wire failure_read failure_wire location_of
    mint reserve draw_step generation generation_std draw_stamp check class_allowed""")
# The two native differential probes are test-only and run in compare.
exports=set(re.findall(r'^pub fn (ea_\w+)\(',(s/'abi/api.rs').read_text(),re.M))
assert required==exports-{'ea_admission_probe','ea_sample_probe'},exports^required
print('verified production exports',len(required))
