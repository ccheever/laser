"""Expose the exact path length routines omitted from the style path parser."""
from pathlib import Path
from focus import decl

marker="// Path measurement declarations from vendor/svg-parse.\n"

def selected():
    need={'SvgCurve','svg_segment','svg_curve','svg_distance','svg_cubic_length','svg_length'}
    parts=[]
    for stem in ('types','segments','geometry'):
        raw=Path('vendor/svg-parse/'+stem+'.lsrk').read_text()
        methods=list(decl.finditer(raw))
        for i,entry in enumerate(methods):
            if entry[1] in need:
                need.remove(entry[1])
                limit=methods[i+1].start() if i+1<len(methods) else len(raw)
                part=raw[entry.start():limit].removeprefix('@export_abi\n')
                parts.append(part.split('\n//')[0].rstrip())
    assert not need,need
    return marker+'\n\n'.join(parts)+'\n'

def verify():
    body=Path('shared/linked/geometry.lsrk').read_text()
    assert body.count(marker)==1 and body.endswith(selected()),'SVG length provider drift'
