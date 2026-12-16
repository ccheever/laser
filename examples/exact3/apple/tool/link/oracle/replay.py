import json
from pathlib import Path

def lit(x):
    if isinstance(x,bool): return str(x).lower()
    if isinstance(x,int): return str(x)
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92,96) else '\\x%02x'%b for b in x.encode())+'"'

def writer(call,want,extra="",check=""):
    n=len(want.encode())
    return f"""facets fuel
	var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
	{extra}let n={call}, edit dst: dst.as_mut_slice())
	return n=={n}{check} and dst.as_slice().eq_at(0,{lit(want)})"""

def case(kind,v,want):
    a=list(map(lit,v)) if kind!="fixtures" else list(map(lit,v[0]))
    if kind=="guard":
        return f"""facets fuel
	var f: FixedArray[u8,103]=fixed_new()
	f[at_link_dialog_commands_bit]={int(v[1])}
	f[at_link_back_guards_bit]={int(want)}
	var b: Arena[u8]=arena_new(0)
	if not at_link_defines(f: f.as_slice(), app: {a[0]}, probe: b"", separate: false, ordinary: false, edit b:): return false
	let guards=base_find(s: b.as_slice(), needle: b"-D\\x00BACK_GUARDS\\x00", start: 0)>=0
	let commands=base_find(s: b.as_slice(), needle: b"-D\\x00DIALOG_COMMANDS\\x00", start: 0)>=0
	return guards=={lit(want)} and commands=={a[1]}"""
    if kind=="entitle":
        return f"return at_link_entitle(simulator: {a[0]}, native_views: {a[1]}, has_account_origin: {a[2]})=={lit(want)}"
    if kind=="source":
        return writer(f'at_link_source_paths(root: b"/checkout", output: {a[0]}, sdk: {a[1]}',want)
    if kind=="link": return writer('at_link_paths(root: b"/checkout"',want)
    if kind=="archive":
        return writer(f'at_link_catalogue_archive(store: b"/store", directory: {a[1]}, piece: {a[2]}, simulator: {a[0]}',want)
    if kind=="fold":
        success=want.startswith("apple/")
        return writer(f'at_fold_sdk_source(s: {a[0]}, edit scratch: tmp.as_mut_slice(), edit status: st.as_mut_slice()',want,
            'var tmp: FixedArray[u8,512]=fixed_new()\n\tvar st: FixedArray[u32,1]=fixed_new()\n\t',
            " and st[0]>=1 and st[0]<=2" if success else " and st[0]>2")
    if kind=="fixtures":
        return writer(f'at_link_fixtures(a: {a[0]}, c: {a[1]}, d: {a[2]}, e: {a[3]}, search: {a[4]}, edit scratch: tmp.as_mut_slice()',want,'var tmp: FixedArray[u8,512]=fixed_new()\n\t')
    if kind=="hook": return writer(f"at_link_hook(index: {a[0]}",want)
    if kind=="prefix": return writer(f"at_link_prefix(image: {a[0]}",want)
    if kind=="blur": return writer(f"at_link_blur(universal: {a[0]}, used: {a[1]}, tier: {a[2]}",want)
    if kind=="text": return writer(f"at_link_text(styles: {a[0]}, typography: {a[1]}, reloadable: {a[2]}, trim: false",want)
    if kind=="deployment": return writer(f"at_link_deployment(simulator: {a[0]}, kind: {int(v[1])}, version: {a[2]}",want)
    if kind=="video":
        ext=lit(v[3]) if len(v)>3 else 'b""'
        return writer(f"at_link_video_fixture(canvas: {a[0]}, resident: {a[1]}, controls: {a[2]}, external: {ext}",want)
    raise ValueError(kind)

def test_cases(kinds=None):
    for i,(kind,*values,want) in enumerate(json.loads(Path("oracle/vectors.json").read_text())):
        if kinds and kind not in kinds: continue
        yield f"pub fn test_link_{kind}_{i}() -> bool:\n\t{case(kind,values,want)}\n"
