"""Exercise the real merge pass control with the data movement elided."""


def width_test(source):
    # An ordinary input for the last u32 pass needs >24 GiB of scratch.
    # Preserve the initialization, loop condition and update verbatim.
    sort = source.split('fn web_pages_sort(', 1)[1].split('\n\treturn true', 1)[0]
    init = sort[sort.index('\tvar width:'):sort.index('\t\tvar lo:')]
    update = sort.split('\t\t\tids[k]=tmp[k]\n', 1)[1]
    return ('fn web_pages_final_width(n: u32) -> u32:\n\tfacets fuel\n'
            + init + update + '\n\treturn width\n\n' + '''pub fn test_web_pages_width_limit() -> bool:
	if web_pages_final_width(3)!=2: return false
	if web_pages_final_width(2147483648)!=1073741824: return false
	return web_pages_final_width(4294967294)==2147483648
''')


def merge_guard(source):
    # Probe the exact loop condition before sorting. A <= mutant otherwise
    # never advances at lo==n. No timeout is counted as a test refusal.
    sort=source.split('fn web_pages_sort(',1)[1]
    condition=sort.split('var lo: u32=0',1)[1].split('while ',1)[1].split(':',1)[0]
    return ('fn web_pages_merge_more(lo, n: u32) -> bool:\n\treturn '+condition+'\n\n'
            'pub fn test_web_pages_merge_guard() -> bool:\n'
            '\treturn web_pages_merge_more(lo: 1, n: 2) and not web_pages_merge_more(lo: 2, n: 2)\n')
