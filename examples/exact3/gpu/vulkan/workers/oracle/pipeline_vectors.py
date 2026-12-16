from pathlib import Path

def parameters(names, values):
    if len(names) != len(values):
        raise ValueError(f"expected {len(names)} fields, got {len(values)}")
    return ", ".join(f"{name}: {x}" for name,x in zip(names,values))


def render(oracle):
    sources=[(oracle/"pipeline_tests.lsrk").read_text()]
    rows=(oracle/"pipeline-vectors").read_text().splitlines()
    prev=previous_flags=None
    for i,row in enumerate(rows):
        kind,*values=row.removesuffix(" -").split()
        reset=kind=="call" and values[0]!=previous_flags
        previous_flags=values[0]
        if reset or kind!=prev or i%12==0:
            if prev: sources.append("\treturn true")
            sources.append(f"\npub fn test_gv_pipeline_{i}() -> bool:\n\tfacets fuel")
            if kind=="call":
                sources.append("\tvar t: FixedArray[u64, 4]=fixed_new()")
                if prev=="call" and not reset:
                    for j,n in enumerate(initial):
                        sources.append(f"\tt[{j}]={n}")
            prev=kind
        if kind=="call":
            names="flags code n take result lost warmed frame warm after_frame after_warm".split()
            params=parameters(names,values[:11])
            initial=values[5:7]+values[9:11]
            data="".join("\\x%02x"%int(e) for e in values[11].split(",")) if len(values)>11 else ""
            expr=f'gv_workers_pipeline_call(edit totals: t.as_mut_slice(), {params}, effects: b"{data}")'
        elif kind=="cache":
            names="limit reported first written second answer size code calls".split()
            params=parameters(names,values)
            expr=f"gv_workers_pipeline_read({params})"
        else: raise ValueError(kind)
        sources.append(f"\tif not {expr}: return false")
    sources.append("\treturn true")
    return len(rows),"\n".join(sources)+"\n"
