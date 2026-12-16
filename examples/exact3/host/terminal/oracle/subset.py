"""Keep the same tests and their transitive call graph for focused fault runs."""
import re

def subset(code,tests,name):
    entry = dict(
        lib="snap columns",raster="sextant fit",color="color digit env",grid="axis intersection url edge pointer sgr screen",paint="snap field",
        measure="columns wrap cluster offer",pointer="edge pointer",surface="frame format slot",image="evict pixel half header emit protocol",
        keys="decode key",handlers="fixture",unix="osc poll",reload="overlay",input="paste",ibex="ibex",
        inline="view",vt="queries",host="scroll")
    focused=dict(
        handlers="route_edges body",unix="unix_edges guard startup",keys="paste_capacity window_bounds decoder_room decoder_partial",raster="bad_fit scalars blit",measure="bad_wrap bad_metrics measure_edges stream loan_edges",grid="bad_planes bad_url bad_screen grid_store grid_edges link_store", paint="paint_edges snap_short bad_field insets viewport",pointer="bad_planes",image="image_limits image_paths protocol_capacity image_edges",
        surface="refusals mounts",color="color_capacity digits dynamic_bytes dynamic_offsets",host="armed host_edges scroll_edges publication scroll_boundary settle",ibex="faults ibex_retire",
        inline="inline_edges history retirement query_credit pending mixed_history",vt="vt_edges scrolled retirement vt_progress",reload="reload_keys reload_edges retirement overlay_spans",input="input_edges input_state edit motion")
    from replay import replay
    vectors='\n'.join(line for line in tests.splitlines() if line.split()[0] in entry[name].split())
    tests=replay(vectors)
    records=re.findall(r"^(?:pub )?record \w+:\n(?:\t[^\n]*\n)+",code,re.M)
    code=re.sub(r"^(?:pub )?record \w+:\n(?:\t[^\n]*\n)+","",code,flags=re.M)
    fns={}
    for block in re.split(r"(?=^(?:pub )?fn )",code+"\n"+tests,flags=re.M):
        m=re.match(r"(?:pub )?fn (\w+)",block)
        if not m: continue
        fns[m[1]]=re.split(r"^(?:@|const )",block,flags=re.M)[0]
    roots={n for n in fns if n.startswith("test_term_") and
           (n[10:].isdigit() or n[10:] in entry[name].split()+focused.get(name,"").split()+["slot_trace","key_trace"])}
    assert roots, name
    reach=set()
    while roots:
        fn=roots.pop()
        if fn in reach: continue
        reach.add(fn)
        roots.update(n for n in re.findall(r"\b(\w+)\(",fns[fn]) if n in fns)
    body="\n".join(v for n,v in fns.items() if n in reach)
    constants=[s for s in code.splitlines() if s.startswith("const ") and s.split()[1].rstrip(":") in body]
    return "\n".join(constants+[row for row in records if row.split(":")[0].split()[-1] in body]+[body])
