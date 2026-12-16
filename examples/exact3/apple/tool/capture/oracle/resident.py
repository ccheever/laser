"""Confirm the isolated Canvas preflight after a shared Cargo path collision."""
import json,os,shutil
from workspace import work,tool,original,tree
from adapter.install import install
from suites import suite

def confirm():
    assert (work/'.private').exists() and tree.resolve()!=original
    assert os.environ['CARGO_TARGET_DIR']==str(work/'cargo')
    # Undo only the scratch overlay. Preserve every input of the fixture.
    for filename in ['lib.rs','build/captured_inputs.rs','build/sharing.rs','build/clipboard.rs']:
        shutil.copyfile(original/'apple/tool/src'/filename,tool/'src'/filename)
    (tool/'build.rs').unlink()
    (tool/'src/capture_bridge.rs').unlink()
    for filename in ['tables.rs','views.rs','swift.rs']:
        (tool/'src/capture_bridge'/filename).unlink(missing_ok=True)
    (tool/'src/capture_bridge').rmdir()
    rows={}
    for label in ['stock','adapted']:
        if label=='adapted':install()
        rows[label]=suite(label,'resident',['exact-apple-tool','--lib','--','--test-threads=1',
            'resident_preflight_admits_canvas_with_explicit_no_material_and_refuses_active_or_dynamic'])
        (work/'resident.json').write_text(json.dumps(rows,indent=2))
    assert all(r['passed']==1 and not r['failed'] for r in rows.values())

if __name__=='__main__': confirm()
