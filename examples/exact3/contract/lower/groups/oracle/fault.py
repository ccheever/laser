"""Poison each operation's result. Require at least one failure per operation."""
import re

def poison(source):
    original='pub fn cl_groups_query(op: u32, x: Slice[u8], edit dst: Slice[u8]) -> u32:'
    assert source.count(original)==1
    body=source.replace(original,'''pub fn cl_groups_query(op: u32, x: Slice[u8], edit dst: Slice[u8]) -> u32:
  facets no_gc, fuel
  let answer=cl_g_fault_original(op:, x:, edit dst:)
  return answer^1

fn cl_g_fault_original(op: u32, x: Slice[u8], edit dst: Slice[u8]) -> u32:''')
    return body.replace('b"chevron.right"','b"chevron.left"')

def refusals(output,observed):
    assert 'FAIL test_cl_groups_accessory_' in output
    failed=set(re.findall(r'FAIL test_cl_groups_(op\d+)_',output))
    assert failed==set(observed),(set(observed)-failed,failed-set(observed))
    return len(failed)+1
