from pathlib import Path


def price_test(lines):
    body = """pub fn test_ch_price() -> bool:
	facets no_gc, fuel
	var pairs: FixedArray[u64, 32]=fixed_new()
	var dst: FixedArray[u64, 2]=fixed_new()
"""
    for line in lines:
        tag, a, b, *pairs = line.split()
        for i, x in enumerate(pairs):
            body += f"\tpairs[{i}]={x}\n"
        body += f"\tif ch_price(pairs: pairs.as_slice().take({len(pairs)}), edit dst: dst.as_mut_slice())!={tag}: return false\n"
        body += f"\tif dst[0]!={a} or dst[1]!={b}: return false\n"
        overflow=sum(map(int,pairs))+32+3*len(pairs)>2**64-1
        body += f"\tif ch_price_mode(pairs: pairs.as_slice().take({len(pairs)}), checked: true, edit dst: dst.as_mut_slice())!={3 if overflow else tag}: return false\n"
        body += f"\tif dst[0]!={a} or dst[1]!={b}: return false\n"
    body += """	if ch_price(pairs: pairs.as_slice().take(1), edit dst: dst.as_mut_slice())!=2: return false
	return ch_price(pairs: pairs.as_slice(), edit dst: dst.as_mut_slice().take_mut(1))==2
"""
    return Path("price.lsrk").read_text() + "\n" + body
