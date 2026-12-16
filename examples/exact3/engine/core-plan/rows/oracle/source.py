import os,re,owners
from pathlib import Path

def select(file,names):
    text=Path(file).read_text()
    result=''
    for name in names.split():
        block,=re.findall(r'^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n[\t ]+[^\n]*)*',text,re.M)
        result+=block+'\n'
    return result

def source():
    text=Path('vendor/base/007/text.lsrk').read_text()
    if Path('../vendor/base/text.lsrk').exists():
        assert text==Path('../vendor/base/text.lsrk').read_text()
    assert Path('vendor/read.lsrk').read_text() in Path('vendor/core/types.lsrk').read_text()
    base=text[text.index('pub fn base_scalar('):text.index('// Case data')]
    base+=select('vendor/eval/strings.lsrk','CE_BAD CE_SPACE ce_width ce_scalar ce_valid ce_rank')
    base+=select('vendor/eval/value.lsrk','ce_end ce_value_len ce_valid_value ce_text_cmp')
    base+=select('vendor/eval/expressions.lsrk','ce_compare ce_equal')
    base+=select('vendor/eval/wire.lsrk','CE_WIDTH ce_instruction')
    base+=select('vendor/data/lib.lsrk','CD_PAGE_CELLS cd_cell')
    return base+'\n'.join(owners.inline(Path(p).read_text()) for p in Path('join.txt').read_text().splitlines() if p!='owner.lsrk' and Path(p).stem not in owners.units)


def check_base():
    snapshots=Path(os.environ.get('CP_BASE_DIR','../../../base'))/'snapshot'
    candidates=sorted(snapshots.glob('[0-9][0-9][0-9]'))
    assert candidates,snapshots
    for copy in Path('vendor/base').glob('*/*.lsrk'):
        content=copy.read_bytes()
        same=[d.name for d in candidates if (d/copy.name).is_file() and (d/copy.name).read_bytes()==content]
        print(copy,'matches snapshot',same,flush=True)
        assert candidates[-1].name in same,copy
