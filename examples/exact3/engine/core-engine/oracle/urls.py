"""Routed opens using the real plan in the engine saved-image tests."""
from pathlib import Path
import json
import os
import shutil
import struct
from sides import literal
import ce_providers
import join
import stack


def cases(text):
    plan, *rows = [json.loads(row) for row in text.splitlines()]
    extent = max([len(plan)] + [len(row[4]) for row in rows if row[0] is None])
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

fn ce_url_case(data, raw: Slice[u8], mode, reason: u32, detail, fix: Slice[u8]) -> bool:
	facets fuel
	let length=data.len/4
	var plan: FixedArray[u32,{extent}]=fixed_new()
	for i in 0..<length: plan[i]=data.read_u32_le(i*4)
	var a: FixedArray[u32,8192]=fixed_new()
	let result=cr_canonical(plan:plan.as_slice().take(length),raw:,mode:,origin:b"",edit a:a.as_mut_slice())
	if a[1]!=0 or a[2]!=reason: return false
	if reason==0: return ce_url_equal(a:a.as_slice(),p:result,text:detail)
	if not ce_url_equal(a:a.as_slice(),p:a[3],text:detail): return false
	return ce_url_equal(a:a.as_slice(),p:a[4],text:fix)
"""
    for i, (url, reason, detail, fix, *other) in enumerate(rows):
        wire = plan if url is not None else other[0]
        words = literal(struct.pack(f'<{len(wire)}I', *wire))
        tests += f"""
@export_abi
fn test_ce_url_{i}() -> bool:
	facets fuel
	return ce_url_case(data:{words},raw:{literal((url or '').encode())},mode:{2 if url is None else 0},reason:{reasons.index(reason)},detail:{literal(detail.encode())},fix:{literal(fix.encode())})
"""
    return tests


def test(c):
    # stack.test has already captured the stock artifact list.
    from adapter import canonical
    canonical.install(c.scratch)
    probe = c.scratch / 'urls.rs'
    shutil.copy('oracle/urls.rs', probe)
    shutil.copy('vendor/engine/core-route/oracle/adapter/wire.rs', c.scratch / 'wire.rs')
    shutil.copy('oracle/url_generated.rs', c.scratch / 'url_generated.rs')
    c.build('urls', join.base + join.join('engine/launch') + ce_providers.canonical(join.base))
    os.environ['CE_URL_BINDINGS'] = str(c.abi / 'urls.rs')
    raw = stack.driver(c, probe, ['-O', '--cfg', 'generated', '-L', c.abi, '-lstatic=urls'],
                       extra=('exact_core_route', 'exact_route', 'exact_location'))
    first, text = raw.split('\n', 1)
    counts, opens = json.loads(first)
    assert sum(opens) == 1_000_000 and min(opens) > 0
    assert sum(counts) == 1_000_000 and 0 < counts[0] < sum(counts)
    assert text == Path('oracle/urls.jsonl').read_text()
    source = ce_providers.canonical().replace('pub fn test_loc_policy(', '@export_abi\npub fn test_loc_policy(')
    entry = c.replay('urls', source, cases(text), [
        ('strict URL', 'if mode==2: return loc_buf', 'if mode==0: return loc_buf'),
        ('fragment', 'return loc_canonical(edit a:, s:, frag: true, legacy: false)',
         'return loc_canonical(edit a:, s:, frag: false, legacy: false)'),
        ('path selection', 'var s=loc_lit(edit a:, b: raw)', 'var s=loc_lit(edit a:, b: origin)'),
    ])
    entry['table_checks'] = sum(json.loads(line)[0] is None for line in text.splitlines()[1:])
    assert entry['table_checks'] == 8
    entry['generated'] = dict(seed='71d89b55', accepted=counts[0], refusals=counts[1:], admission=opens)
    entry['commands'].append('rustc -O --cfg generated oracle/urls.rs against stock artifacts and liburls.a then urls')
    print('generated URLs', entry['generated'], flush=True)
