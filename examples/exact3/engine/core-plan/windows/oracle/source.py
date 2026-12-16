from pathlib import Path
import re,os
parent=Path(os.environ.get('CP_WINDOWS_ROOT','.')).resolve().parent

def pick(path,names):
    s=(parent/path).read_text()
    result=''
    for name in names.split():
        block,=re.findall(r'^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n[\t ]+[^\n]*)*',s,re.M)
        result+=block+'\n'
    return result

def source():
    text=(parent/'vendor/base/text.lsrk').read_text()
    base=text[text.index('pub fn base_scalar('):text.index('// Case data')]
    base+=pick('links/catalogue.lsrk','CP_LINKS_KINDS cp_carried_kind')
    return base+'\n'.join(Path(name).read_text() for name in Path('join.txt').read_text().splitlines() if name not in ('owner.lsrk','bands.lsrk','providers.lsrk','zeroes.lsrk','zero_owner.lsrk'))

def index_source():
    from trace import join
    old=Path.cwd()
    try:
        os.chdir(parent)
        base=join()
    finally:
        os.chdir(old)
    base+=pick('shared/mounted.lsrk','cp_mounted_member cp_mounted_instances')
    base+=pick('lists/margin.lsrk','cp_margin_resolve')
    base+=pick('rows/turn.lsrk','cp_rows_identical')
    body=Path('feedback.lsrk').read_text()+Path('bands.lsrk').read_text()+Path('providers.lsrk').read_text()
    return base+'\n'+re.sub(r'^from "types.lsrk" import .*$', '',body,flags=re.M)

def zero_source():
    text=(parent/'vendor/base/text.lsrk').read_text()
    src=text[text.index('pub fn base_scalar('):text.index('// Case data')]
    src+=pick('rows/runs.lsrk','CP_ROWS_NONE')
    for file in ('vendor/read','vendor/core/ordered','index','readers'):
        src+=(parent/'rows'/(file+'.lsrk')).read_text()+'\n'
    return src+Path('zeroes.lsrk').read_text()
