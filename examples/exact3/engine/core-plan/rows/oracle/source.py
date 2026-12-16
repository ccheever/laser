import os,re,owners
from pathlib import Path

def select(file,names):
    text=Path(file).read_text()
    result=''
    for name in names.split():
        block,=re.findall(r'^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n[\t ]+[^\n]*)*',text,re.M)
        result+=block+'\n'
    return result

def pages():
    src=''
    src+=select('vendor/plan/code/page.lsrk','plan_bytecode_page_derive plan_code_invalid_page plan_bytecode_page_projection plan_code_no_page')
    src+=select('vendor/plan/shared/rows.lsrk','PLAN_NONE')
    src+=select('vendor/plan/types.lsrk','PlanPageProjection PLAN_OK PlanReader PlanError PlanCodeError plan_code_error_at PLAN_BAD_CODE PLAN_CODE_BAD_INDEX PLAN_CODE_BAD_ENUM PLAN_CODE_NON_FINITE PLAN_TRUNCATED plan_error PLAN_CODE_UNKNOWN_OPCODE PLAN_CODE_TRUNCATED PlanInstruction plan_code_fit PlanCode')
    src+=select('vendor/plan/reader.lsrk','plan_sticky_failed plan_reader_word plan_reader_bytes plan_reader_remaining plan_reader_u8 plan_reader_is_empty plan_reader_new')
    src+=select('vendor/plan/code/decode.lsrk','plan_bytecode_instructions plan_bytecode_decode plan_code_step plan_code_operand plan_code_error PLAN_CODE_PAGES plan_code_paged PLAN_CODE_STRINGS plan_code_width')
    src+=select('vendor/plan/code/layout.lsrk','PLAN_CODE_LAYOUT')
    src+=select('vendor/plan/shared/records.lsrk','PlanBytes')
    src+=select('vendor/plan/code/unsettled.lsrk','plan_code_derive')
    # The shared graph provides the reader and layout. Its join omits
    # these private page/decode helpers. Verify the group-local names
    # against the pinned plan text on each standalone build.
    local=set('''plan_bytecode_page_derive plan_code_invalid_page plan_bytecode_page_projection plan_code_no_page
PlanPageProjection plan_code_error_at PLAN_BAD_CODE PLAN_CODE_BAD_INDEX
PLAN_CODE_BAD_ENUM PLAN_CODE_NON_FINITE PLAN_CODE_UNKNOWN_OPCODE PLAN_CODE_TRUNCATED
PlanInstruction plan_reader_is_empty plan_bytecode_instructions plan_bytecode_decode
plan_code_step plan_code_operand plan_code_error PLAN_CODE_PAGES
plan_code_paged PLAN_CODE_STRINGS plan_code_width'''.split())
    shared=private=''
    for block in re.findall(r'^(?:pub )?(?:fn|record|const) \w+\b[^\n]*(?:\n[\t ]+[^\n]*)*',src,re.M):
        name=re.search(r'(?:fn|record|const) (\w+)',block)[1]
        if name in local:private+=block+'\n'
        else:shared+=block+'\n'
    for name in sorted(local):
        prefix='CP_ROWS_' if name.isupper() else ('CpRows' if name[0].isupper() else 'cp_rows_')
        private=re.sub(r'\b'+name+r'\b',prefix+name,private)
    assert private==Path('vendor/plan/rows_page.lsrk').read_text()
    return shared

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
    return base+pages()+'\n'.join(owners.inline(Path(p).read_text()) for p in Path('join.txt').read_text().splitlines() if p!='owner.lsrk' and Path(p).stem not in owners.units)


def check_base():
    snapshots=Path(os.environ.get('CP_BASE_DIR','../../../base'))/'snapshot'
    candidates=sorted(snapshots.glob('[0-9][0-9][0-9]'))
    assert candidates,snapshots
    for copy in Path('vendor/base').glob('*/*.lsrk'):
        content=copy.read_bytes()
        same=[d.name for d in candidates if (d/copy.name).is_file() and (d/copy.name).read_bytes()==content]
        print(copy,'matches snapshot',same,flush=True)
        assert candidates[-1].name in same,copy
