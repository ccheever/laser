"""Specialize the arena accessors to K slice loans for freestanding Wasm."""
from pathlib import Path
import re


def storage(source):
    source = source.replace('let removed=text.len-end\n\tfor i in 0..<removed:\n\t\ttext.pop()',
                            'if text[0]>end: text[0]=end')
    source = source.replace('Arena[GsTie]', 'Slice[u32]').replace('Arena[u8]', 'Slice[u32]')
    source = source.replace('ties.len', 'ties[0]').replace('text.len', 'text[0]')
    source = source.replace('ties.at(slot)', 'gs_note_get(ties:, slot:)')
    source = source.replace('ties.at(i)', 'gs_note_get(ties:, slot: i)')
    source = source.replace('text.at(key.first+j)', 'as_u8(text[1+key.first+j])')
    source = source.replace('ties.push(tie)', 'gs_note_push(edit ties:, tie:)')
    source = source.replace('text.push(key[i])', 'gs_key_push(edit text:, byte: key[i])')
    source = source.replace('text.pop()', 'text[0]-=1').replace('ties.pop()', 'ties[0]-=1')
    source = source.replace('counts.len', 'as_u32(counts[0])')
    source = source.replace('counts.push(0)', 'gs_count_push(edit counts:)')
    source = source.replace('counts.pop()', 'counts[0]-=1')
    source = source.replace('counts.at(count)', 'counts[count+1]')
    source = source.replace('counts.at(i)', 'counts[i+1]')
    source = source.replace('counts[count]=', 'counts[count+1]=')
    source = source.replace('counts[i]=', 'counts[i+1]=')
    # Caller buffers have a length header. Only translate the storage
    # primitives. Every branch of the actual transition stays in the source.
    source = source.replace('Arena[GsHold]', 'Slice[u32]').replace('Arena[', 'Slice[')
    source = source.replace('cells[page]', 'cells[page+1]').replace('cells[i]', 'cells[i+1]')
    source = re.sub(r'cells\.at\((\w+)\)', r'cells[\1+1]', source)
    source = source.replace('cells.len', 'cells[0]').replace('cells.pop()', 'cells[0]-=1')
    source = source.replace('cells.push(GS_NONE)', 'gs_slots_push(edit cells:)')
    source = source.replace('slots.len', 'as_u32(slots[0])')
    source = source.replace('slots[id]', 'slots[id+1]')
    source = re.sub(r'slots\.at\((\w+)\)', r'slots[\1+1]', source)
    source = source.replace('slots.push(1)', 'gs_slab_push(edit slots:)')
    # A slice of u32 has no destructors. Truncation moves its end directly.
    source = source.replace('while terms.len>n:\n\t\tinvariant terms.len>=n\n\t\tterms.pop()',
                            'if terms[0]>n: terms[0]=n')
    source = source.replace('terms.len', 'terms[0]').replace('stack.len', 'stack[0]')
    source = source.replace('terms.pop()', 'terms[0]-=1').replace('stack.pop()', 'stack[0]-=1')
    source = source.replace('terms.push(columns[i])', 'gs_terms_push(edit terms:, value: columns[i])')
    source = source.replace('stack.push(pending)', 'gs_stack_push(edit stack:, h: pending)')
    source = source.replace('terms.at(shape.terms.first+(ask>>2))', 'terms[1+shape.terms.first+(ask>>2)]')
    source = re.sub(r'terms\.at\(([^)]+)\)', r'terms[1+\1]', source)
    source = re.sub(r'stack\.at\(([^)]+)\)', r'gs_stack_get(stack:, slot: \1)', source)
    source = re.sub(r'stack\[(slot|end)\]=(\w+)', r'let stored=gs_stack_set(edit stack:, slot: \1, h: \2)', source)
    assert not re.search(r'(stack|slots|terms)\.(push|pop|at|len)', source)
    return source


def fixture(body):
    # Only the root test function creates storage. A helper accepts the loan.
    for key, size in [('cells', 130), ('slots', 1026), ('stack', 28), ('terms', 21), ('text', 2049), ('ties', 225), ('counts', 40)]:
        local = re.search(r'var '+key+r': Arena\[(\w+)\]=arena_new\((\d+)\)', body)
        if not local:
            continue
        elem, budget = local.groups()
        if int(budget):
            width = {'cells': 4, 'text': 1, 'ties': 28}.get(key, 8)
            words = 7 if key == 'ties' else 1
            size = 1 + int(budget)//width*words
        if key in ('ties', 'text'):
            elem = 'u32'
            body = body.replace(f'{key}.len', f'{key}.at(0)')
            body = body.replace(f'gs_tie_key(ties:, {key}:,', f'gs_tie_key(ties:, {key}: {key}.as_slice(),')
            body = body.replace(f'gs_compare_tie(ties:, {key}:,', f'gs_compare_tie(ties:, {key}: {key}.as_slice(),')
        body = body.replace(local[0], f'var {key}: FixedArray[{elem.replace("GsHold","u32")}, {size}]=fixed_new()')
        body = body.replace(f'edit {key}:', f'edit {key}: {key}.as_mut_slice()')
        body = body.replace(f'({key}:,', f'({key}: {key}.as_slice(),')
        if key == 'cells':
            body = body.replace('gs_slots_present(cells:)', 'gs_slots_present(cells: cells.as_slice())')
    return storage(body)


def bounded(group, src, tests):
    root = {'slots': 'base/page', 'page': 'base/page', 'holds': 'holds', 'ties': 'base'}[group]
    helper = 'directory_bounded.lsrk' if group == 'slots' else 'bounded.lsrk'
    helpers = (Path(root)/helper).read_text()
    code = helpers + '\n' + storage(src)
    cases = ''.join(map(fixture, re.split(r'(?=^(?:pub )?fn )', tests, flags=re.M)))
    if group in ('page', 'holds', 'ties', 'slots'):
        cases += '\n' + (Path('oracle')/group/'capacity.lsrk').read_text()
    cases = cases.replace('pub fn test_gs_', '@export_abi\npub fn test_gs_')
    assert 'arena_new' not in cases
    return code, cases
