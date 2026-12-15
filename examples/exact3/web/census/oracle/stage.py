from pathlib import Path
import re

def stage_records(work):
    # Import the existing sibling's path API with its private UTF-8 dependency.
    helper = Path('../records/vendor/diag/text.lsrk').read_text()
    utf = re.search(r'(?m)^fn dg_utf.*(?:\n\t[^\n]*)*',helper)[0]
    src = Path('../records/names.lsrk').read_text()
    (work/'names.lsrk').write_text('from "text.lsrk" import base_validate\n'+utf+'\n'+src)
    (work/'plan.lsrk').write_text(facts_path())


def facts_path():
    types=Path('../facts/vendor/plan/types.lsrk').read_text()
    none=re.search(r'(?m)^const PLAN_NONE: .*',types)[0]
    plan=Path('../facts/plan.lsrk').read_text()
    arm=plan.index('pub fn web_plan_baked_arm')
    end=plan.index('\n// The caller passes',arm)
    return none+'\n'+plan[arm:end]
