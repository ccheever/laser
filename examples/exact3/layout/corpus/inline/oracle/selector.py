"""Replay the three original digest families with unrelated inputs poisoned."""
import json
import lzma
from pathlib import Path
import sys

BASE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(BASE.parent/'oracle'))
from check import join, raw, test


def parts():
    files = (BASE/'join.txt').read_text().splitlines()
    assert files.pop() == 'selector.lsrk'
    return join([BASE/f for f in files]), selection()


def selection():
    shared = BASE.parent
    return join([shared/'shared.lsrk', shared/'shared/digests.lsrk', BASE/'selector.lsrk'])


def vectors():
    code = '''
fn lci_check_inputs(family, browser, observation, paragraph, font, html, expected: Slice[u8], required: u32) -> bool:
	facets fuel
	var work: FixedArray[u8, 16384]=fixed_new()
	var dst: FixedArray[u8, 32]=fixed_new()
	for i in 0..<32: dst[i]=42
	if lc_inline_digest_inputs(family:, browser:, observation:, paragraph:, font:, html:, edit work: work.as_mut_slice().take_mut(required-1), edit dst: dst.as_mut_slice()): return false
	for i in 0..<32:
		if dst[i]!=42: return false
	if lc_inline_digest_inputs(family:, browser:, observation:, paragraph:, font:, html:, edit work: work.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(31)): return false
	for i in 0..<32:
		if dst[i]!=42: return false
	if not lc_inline_digest_inputs(family:, browser:, observation:, paragraph:, font:, html:, edit work: work.as_mut_slice().take_mut(required), edit dst: dst.as_mut_slice()): return false
	return lci_same(a: dst.as_slice(), b: expected)
'''
    families = ['inline-pieces', 'paragraph-line-edges', 'places-at-text-edges']
    with lzma.open(BASE/'oracle/digests.jsonl.xz') as stream:
        for i, (family, line) in enumerate(zip(families, stream, strict=True)):
            name, page, extra, html, digest = json.loads(line)
            assert name == family
            active = (page, bytes(extra))
            poison = (b'!', b'?')
            browser, observation, paragraph, font = (*active, *poison) if i == 0 else (*poison, *active)
            required = len(page.encode()) + len(html.encode()) + 2 + (len(extra) if i == 0 else 32)
            assert 0 < required <= 16384
            code += f'''
pub fn test_lc_select_digest_{i}() -> bool:
	facets fuel
	return lci_check_inputs(family: {raw(name)}, browser: {raw(browser)}, observation: {raw(observation)}, paragraph: {raw(paragraph)}, font: {raw(font)}, html: {raw(html)}, expected: {raw(digest)}, required: {required})
'''
    return code


def challenge():
    # These valid substitutions must complete and disagree with the Rust digest.
    core = join([BASE/'vendor/base/digest.lsrk', BASE/'compare.lsrk'])
    src = core+'\n'+selection()+'\n'+vectors()
    test(src, 3)
    outcomes = {}
    for label, old, new in [
        ('dispatch', 'lc_control_digest_kind(family:)==1', 'lc_control_digest_kind(family:)==0'),
        ('paragraph pair', 'page: paragraph, font:', 'page: browser, font: observation'),
        ('browser pair', 'page: browser, key: observation', 'page: paragraph, key: font'),
    ]:
        assert src.count(old) == 1
        result = test(src.replace(old, new), 3, bad=True)
        outcomes['selector/'+label] = dict(was=old, became=new, failed=result['failed'], total=3)
    return outcomes


if __name__ == '__main__':
    code = join([BASE/'vendor/base/digest.lsrk', BASE/'compare.lsrk'])
    print(test(code+'\n'+selection()+'\n'+vectors(), 3))
