from pathlib import Path
import shutil,re

def join(work):
    shared=Path('../shared.lsrk') if work!=Path('.') else Path('shared.lsrk')
    if work!=Path('.'):shutil.copy(shared,work)
    for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,work)
    src = 'from "shared.lsrk" import CliStoreRow, CliEnclosingArm, CliUseFrame\nfrom "number.lsrk" import base_display\n'
    src += 'from "text.lsrk" import base_scalar, base_validate\n'
    src += Path('vendor/loader/unicode.lsrk').read_text()+'\n'
    src += Path('quote.lsrk').read_text()+'\n'
    ce=Path('vendor/core_eval')
    lib=(ce/'lib.lsrk').read_text()
    src+=re.search('const CE_WORDS:.*',lib)[0]+'\n'
    src+=re.search('const CE_CALLBACK_WORDS:.*',(ce/'callback.lsrk').read_text())[0]+'\n'
    for f in 'types strings decimal numbers handles expressions value record locale wire bounds'.split():
        src+=(ce/(f+'.lsrk')).read_text()+'\n'
    src+=lib[lib.index('fn ce_frame('):lib.index('fn ce_init(')]
    for f in ['layouts','debug_layouts','debug','tests_json','resolved_use','alias','evaluator']:
        path=Path(f+'.lsrk')
        if path.exists(): src+=path.read_text()+'\n'
    (work/'projection.lsrk').write_text(src)
    return src
if __name__=='__main__':
    import sys
    join(Path(sys.argv[1]))
