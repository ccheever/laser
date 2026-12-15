from pathlib import Path
import shutil,re

def assemble(work, files):
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    shutil.copyfile('../shared.lsrk',work/'shared.lsrk')
    src='''from "shared.lsrk" import CliRustOptions, CliValueCrate
from "text.lsrk" import base_validate, base_compare, base_scalar
from "radix.lsrk" import base_hex_digit
from "json.lsrk" import base_quote, base_unquote, base_json
from "ascii.lsrk" import base_ascii_eq
from "pull.lsrk" import base_pull
'''
    # Link just the dependency declarations used by these two queries.
    types=Path('vendor/plan/types.lsrk').read_text()
    src+=re.search('const PLAN_NONE: .*\n',types)[0]
    for name in ['PlanCode','PlanStrId','PlanIconPathId','PlanResourceSource']:
        src+=re.search('record '+name+':\n(?:\t.*\n)+',types)[0]
    src+=types[types.index('fn plan_code_fit('):types.index('fn plan_range_iter(')]
    src+=Path('vendor/plan/unsettled.lsrk').read_text().split('// A host callback')[0].replace('@export_abi\n','')
    src+=Path('vendor/plan/sources.lsrk').read_text()
    src+=Path('vendor/plan/layout.lsrk').read_text()
    return src+'\n'.join(Path(x).read_text() for x in files)
