import re
def fixture(s,r):
    src=(r/"tests/coverage_oracle.rs").read_text()
    names=re.findall(r"#\[test\]\s*fn (\w+)",src)
    src=src.replace("#[test]","").replace("support/area.rs",str(r/"tests/support/area.rs"))
    (s/"coverage.rs").write_text(src+"\nfn fixtures() {"+ "".join(x+"();" for x in names)+"}\n")

def binary(words):
    return 'b"'+''.join('\\x'+x for w in re.findall('.{8}',words) for x in reversed(re.findall('..',w)))+'"'

def generate(data):
    for i,line in enumerate(data.splitlines()):
        mode,credit,left,src,answer=line.split(" ")
        yield f"""pub fn test_gp_geometry_{i}() -> bool:
	facets no_gc, fuel
	var src: FixedArray[u32,{len(src)//8}]=fixed_new()
	if not gp_words(bytes: {binary(src)},edit words: src.as_mut_slice()): return false
	return gp_replay(mode: {mode},src: src.as_slice(),credit: {credit},left: {left},answer: {binary(answer)},refused: {str(answer=='-').lower()})
"""
