"""Check the pinned K declarations used by the ramp selector but absent from the grammar."""
from pathlib import Path
from focus import decl

marker="// Linked color mixer from vendor/color. Verify with shared/oracle/color_api.py.\n"

def selected():
    names={'ColorEndpoint','ColorMixedColor','ColorInterpolation','COLOR_SHORTER','COLOR_LONGER',
           'COLOR_INCREASING','COLOR_DECREASING','color_adjust_hue','color_kind','color_carried',
           'color_fill','color_blend','color_blend_endpoints','color_endpoint','color_mix'}
    parts=[]
    for name in ['types','hue','mix']:
        text=Path('vendor/color/'+name+'.lsrk').read_text()
        matches=list(decl.finditer(text))
        for i,m in enumerate(matches):
            if m[1] not in names:
                continue
            names.remove(m[1])
            chunk=text[m.start():matches[i+1].start() if i+1<len(matches) else len(text)]
            # Only the style entry points cross the host ABI.
            parts.append(chunk.removeprefix('@export_abi\n').split('\n//')[0].rstrip())
    assert not names,names
    return marker+'\n\n'.join(parts)+'\n'

def verify():
    source=Path('shared/linked/gradient_ramp.lsrk').read_text()
    assert source.count(marker)==1 and source.endswith(selected()),'regenerate the vendor color mixer'

if __name__=='__main__':
    verify()
