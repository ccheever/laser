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
    return base+'\n'.join(Path(name).read_text() for name in Path('join.txt').read_text().splitlines() if name not in ('owner.lsrk','bands.lsrk'))

def index_source():
    from trace import join
    old=Path.cwd()
    try:
        os.chdir(parent)
        base=join()
    finally:
        os.chdir(old)
    return base+'\n'+Path('feedback.lsrk').read_text()+Path('bands.lsrk').read_text()
