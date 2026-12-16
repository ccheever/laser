"""Exercise cursor arithmetic near the ABI limit without a four-GiB allocation."""
from pathlib import Path
from textwrap import dedent,indent

def cursor_cases():
    def section(name,first,last):
        code=Path(name+'.lsrk').read_text().split(first,1)[1].split(last,1)[0]
        return indent(dedent(code).strip(),'\t')
    # Copy the production statements from the current (possibly mutated)
    # source. Only the length of the hypothetical slice is needed here.
    advance=section('names','let stop=i\n','if part==stop')
    separator=section('bytes','key: b"/*}else{*/", start: a)\n','let right=web_routing_marker').replace('s.len','length')
    return f"""
fn web_probe_cursor_advance(value, end: u32) -> u32:
	var i=value
{advance}
	return i

fn web_probe_cursor_middle(middle, length: u32) -> i64:
{separator}
	return as_i64(b)

pub fn test_web_routing_last_cursor() -> bool:
	facets no_gc, fuel
	if web_probe_cursor_advance(value: 4294967294, end: 4294967295)!=4294967295: return false
	if web_probe_cursor_advance(value: 4294967295, end: 4294967295)!=4294967295: return false
	if web_probe_cursor_middle(middle: 4294967285, length: 4294967295)!=4294967295: return false
	return web_probe_cursor_middle(middle: 4294967295, length: 4294967295)==-3
"""
