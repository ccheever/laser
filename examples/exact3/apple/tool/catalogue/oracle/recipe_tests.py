"""Replay path, option and configuration spans exactly, including errors."""


def literal(b):
    return 'b"' + "".join(f"\\x{v:02x}" for v in b) + '"'


def case(i,r):
    args = b""
    cuts = [0]
    for s in r["argv"]:
        args += s.encode()
        cuts.append(len(args))
    n = len(r["fields"])
    parts = [f"pub fn test_at_catalogue_recipe_{i}() -> bool:", "\tfacets fuel",
             f"\tlet root={literal(r['workspace'].encode())}",
             f"\tlet args={literal(args)}",
             f"\tvar cuts: FixedArray[u32, {len(cuts)}]=fixed_new()"]
    for j,val in enumerate(cuts):
        parts.append(f"\tcuts[{j}]={val}")
    parts.extend([f"\tvar fields: FixedArray[u32, {n+1}]=fixed_new()",
                  f"\tfor i in 0..<{n+1}: fields[i]=73",
                  f"\tfor i in 0..<{n}:",
                  f"\t\tif at_catalogue_arguments(args:, cuts: cuts.as_slice(), edit words: fields.as_mut_slice().take_mut(i))!=-{n}: return false",
                  "\t\tif fields[i]!=73: return false",
                  f"\tif at_catalogue_arguments(args:, cuts: cuts.as_slice(), edit words: fields.as_mut_slice().take_mut({n}))!={n}: return false"])
    for j,val in enumerate(r["fields"]+[73]):
        parts.append(f"\tif fields[{j}]!={val}: return false")
    for key in ("directory","archive"):
        want=bytes(r[key])
        n=len(want)
        call=(f"at_catalogue_archive_path(workspace: root, args:, cuts: cuts.as_slice(), "
              f"directory_only: {str(key=='directory').lower()}, edit dst: {key}.as_mut_slice().take_mut(")
        parts.extend([f"\tvar {key}: FixedArray[u8, {n+1}]=fixed_new()",
                      f"\tfor i in 0..<{n+1}: {key}[i]=177",
                      f"\tfor i in 0..<{n}:",
                      f"\t\tif {call}i))!=-{n} or {key}[i]!=177: return false",
                      f"\tif {call}{n}))!={n} or {key}[{n}]!=177: return false",
                      f"\tif not {key}.as_slice().eq_at(0,{literal(want)}): return false"])
    parts.append("\treturn true\n")
    return "\n".join(parts)


def malformed():
    return """pub fn test_at_catalogue_bad_spans() -> bool:
	facets fuel
	var cuts: FixedArray[u32, 3]=fixed_new()
	var words: FixedArray[u32, 6]=fixed_new()
	var dst: FixedArray[u8, 60]=fixed_new()
	words[0]=81
	dst[0]=93
	for i in 0..<4:
		cuts[0]=0
		cuts[1]=1
		cuts[2]=2
		var size: u32=3
		if i==0: size=0
		if i==1: cuts[0]=1
		if i==2: cuts[1]=3
		if i==3: cuts[2]=1
		let input=cuts.as_slice().take(size)
		if at_catalogue_arguments(args: b"-p", cuts: input, edit words: words.as_mut_slice())!=0: return false
		if at_catalogue_archive_path(workspace: b"", args: b"-p", cuts: input, directory_only: false, edit dst: dst.as_mut_slice())!=0: return false
	return words[0]==81 and dst[0]==93
"""
