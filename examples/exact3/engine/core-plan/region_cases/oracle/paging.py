"""Reuse the provider's first pass, error messages and text writer page by page."""
from pathlib import Path

HERE = Path(__file__).resolve().parent


def pages(wire):
    def section(start, end):
        assert wire.count(start)==1 and wire.count(end)==1
        return wire[wire.index(start):wire.index(end,wire.index(start))]

    # Give each invocation at most 11 input bytes per available slot. It
    # stops on the last whole instruction and returns the consumed bytes.
    decode = section('pub fn ce_lower(', '\n\tfor i in 0..<n:\n\t\tlet header=steps[i*2]')
    decode = decode.replace('ce_lower(s:', 'cp_region_cases_decode(base: u64, s:')
    decode = decode.replace('edit steps: Slice[u64]', 'edit steps: Slice[u64], edit used: Slice[u32]')
    decode = decode.replace('while pc<s.len:', 'while pc<s.len and n<steps.len/3:')
    decode = decode.replace('steps[n*2]=head','steps[n*3]=base+as_u64(pc)\n\t\tsteps[n*3+1]=head&0xffffffff')
    decode = decode.replace('steps[n*2+1]=operand','steps[n*3+2]=operand')
    decode += '\n\tused[0]=pc\n\treturn as_u64(n)\n'
    assert 'steps[n*2' not in decode and 'steps[n*3+2]' in decode

    error = section('fn ce_link_error(', 'pub fn ce_linked_body(')
    error = error.replace('ce_link_error(result: u64,', 'cp_region_cases_message(code: u32, detail: u64,')
    error = error.replace('let code=as_u32(result>>32)\n\tlet value=as_u32(result)', 'let value=as_u32(detail)')
    error = error.replace('value: as_u64(value)', 'value: detail')
    error += '''pub fn cp_region_cases_error(code: u32, base, arg: u64, edit dst: Slice[u8]) -> u32:
	var detail=arg
	if code==1: detail+=base
	var w=ce_writer(4294967295)
	if not cp_region_cases_message(code:, detail:, edit dst:, edit w:): return CE_BAD
	return w.pos
'''
    emit = section('pub fn ce_linked_body(', '// A command and a send')
    emit = '''pub fn cp_region_cases_emit(first, last: bool, steps: Slice[u64], edit dst: Slice[u8]) -> u64:
	var w=ce_writer(4294967295)
	if first and not ce_put''' + emit.split('if not ce_put',1)[1]
    emit = emit.replace('let n=as_u32(result)','let n=steps.len/3')
    emit = emit.replace('let h=steps[i*2]', 'let h=steps[i*3+1]').replace('value: h>>32','value: steps[i*3]')
    emit = emit.replace('steps[i*2+1]', 'steps[i*3+2]').replace('if not ce_put(edit dst:, edit w:, s: b"]','if last and not ce_put(edit dst:, edit w:, s: b"]')
    assert 'steps[i*2' not in emit and 'if last and' in emit and 'steps[i*3+2]' in emit
    return '\n'.join([decode,error,emit,(HERE/'pages.lsrk').read_text()])


def suite(plan):
    from replay import select
    wire = (plan/'vendor/engine/core-eval/wire.lsrk').read_text()
    return select(wire,['ce_jump_op']) + (HERE/'pages.lsrk').read_text() + (HERE/'page_test.lsrk').read_text()
