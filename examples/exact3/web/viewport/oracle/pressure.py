"""Exercise a failed allocation without exhausting the machine.

Compile a second, private copy of the exact branch being tested, including
any seeded change, with a zero child queue budget. Keep the root enqueue
and the normal branch unmodified. The fixture has one safe child.
"""
def limited(pointer):
    a=pointer.index('fn web_viewport_branch(')
    b=pointer.index('\n// Publish one hidden mask',a)
    branch=pointer[a:b].replace('fn web_viewport_branch(', 'fn web_viewport_limited_branch(budget: u32, ')
    branch=branch.replace('pending.push(child)','(pending.len<budget and pending.push(child))')
    return '\n'+branch+'''
pub fn test_web_viewport_child_budget() -> bool:
	facets fuel
	var owners: FixedArray[u32,2]=fixed_new()
	var regions: FixedArray[u32,6]=fixed_new()
	regions[0]=1
	regions[2]=1
	regions[3]=1
	regions[4]=1
	var roots: Arena[u32]=arena_new(0)
	if not web_viewport_limited_branch(budget: 1,nodes: owners.as_slice().take(0),regions: regions.as_slice(),owners: owners.as_slice(),arm: 0,edit roots:): return false
	return not web_viewport_limited_branch(budget: 0,nodes: owners.as_slice().take(0),regions: regions.as_slice(),owners: owners.as_slice(),arm: 0,edit roots:)
'''
