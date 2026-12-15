from pathlib import Path
import re

def stage_records(work):
    # Import the existing sibling's path API with its private UTF-8 dependency.
    helper = Path('../records/vendor/diag/text.lsrk').read_text()
    utf = re.search(r'(?m)^fn dg_utf.*(?:\n\t[^\n]*)*',helper)[0]
    src = Path('../records/names.lsrk').read_text()
    (work/'names.lsrk').write_text('from "text.lsrk" import base_validate\n'+utf+'\n'+src)
