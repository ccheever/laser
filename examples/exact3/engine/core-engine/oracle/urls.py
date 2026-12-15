"""Routed opens using the real plan in the engine saved-image tests."""
from pathlib import Path
import json
import shutil
import struct
from sides import literal
import ce_providers
import stack


def cases(text):
    plan, *rows = [json.loads(row) for row in text.splitlines()]
    words = literal(struct.pack(f'<{len(plan)}I', *plan))
    reasons = [None, 'Table', 'Syntax', 'Escape', 'Utf8', 'UnknownRoute', 'UnknownParameter',
               'Duplicate', 'Missing', 'Type', 'Placement', 'Limit']
    tests = f"""
fn ce_url_equal(a: Slice[u32], p: u32, text: Slice[u8]) -> bool:
	facets fuel
	if p==0 or p>=a.len or a[p]!=text.len: return false
	if text.len>=a.len-p: return false
	for i in 0..<text.len:
		if a[p+1+i]!=as_u32(text[i]): return false
	return true

fn ce_url_case(raw: Slice[u8], reason: u32, detail, fix: Slice[u8]) -> bool:
	facets fuel
	let data={words}
	var plan: FixedArray[u32,{len(plan)}]=fixed_new()
	for i in 0..<{len(plan)}: plan[i]=data.read_u32_le(i*4)
	var a: FixedArray[u32,8192]=fixed_new()
	let result=cr_canonical(plan:plan.as_slice(),raw:,mode:0,origin:b"",edit a:a.as_mut_slice())
	if a[1]!=0 or a[2]!=reason: return false
	if reason==0: return ce_url_equal(a:a.as_slice(),p:result,text:detail)
	if not ce_url_equal(a:a.as_slice(),p:a[3],text:detail): return false
	return ce_url_equal(a:a.as_slice(),p:a[4],text:fix)
"""
    for i, (url, reason, detail, fix) in enumerate(rows):
        tests += f"""
@export_abi
fn test_ce_url_{i}() -> bool:
	facets fuel
	return ce_url_case(raw:{literal(url.encode())},reason:{reasons.index(reason)},detail:{literal(detail.encode())},fix:{literal(fix.encode())})
"""
    return tests


def test(c):
    # stack.test has already captured the stock artifact list.
    probe = c.scratch / 'urls.rs'
    shutil.copy('oracle/urls.rs', probe)
    shutil.copy('vendor/engine/core-route/oracle/adapter/wire.rs', c.scratch / 'wire.rs')
    text = stack.driver(c, probe, extra=('exact_core_route', 'exact_route'))
    assert text == Path('oracle/urls.jsonl').read_text()
    source = ce_providers.canonical().replace('pub fn test_loc_policy(', '@export_abi\npub fn test_loc_policy(')
    entry = c.replay('urls', source, cases(text), [
        ('strict URL', 'if mode==2: return loc_buf', 'if mode==0: return loc_buf'),
        ('fragment', 'return loc_canonical(edit a:, s:, frag: true, legacy: false)',
         'return loc_canonical(edit a:, s:, frag: false, legacy: false)'),
        ('path selection', 'var s=loc_lit(edit a:, b: raw)', 'var s=loc_lit(edit a:, b: origin)'),
    ])
    entry['commands'].append('rustc oracle/urls.rs against stock artifact list then urls')
