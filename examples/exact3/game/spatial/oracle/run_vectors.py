"""Encode runs of identical operations, preserving ordinals and every cost."""
from pathlib import Path
import struct,sys
for name in ['set_growth_is_counted_and_amortized','seeded_linear_growth_is_refused','edits_name_only_run_occupancy_changes','masks_grow_and_recycle']:
    data=Path(sys.argv[1],name).read_bytes()
    traces=list(struct.iter_unpack('<17I',data))
    assert traces
    if name.startswith('set_'): assert len(traces)==128000
    merged=[]
    for t in traces:
        if merged:
            n,p=merged[-1]
            same=p[:2]==t[:2] and p[4:]==t[4:]
            if same and ((t[0]==0 and t[2]==p[2]+n and t[3]==p[3]+n) or (t[0]==1 and t[2]==p[2] and t[3]==p[3]-n)):
                merged[-1]=(n+1,p)
                continue
        merged.append((1,t))
    buf=b''.join(struct.pack('<18I',n,*t) for n,t in merged)
    Path(sys.argv[1],name+'.bin').write_bytes(buf)
    literal='b"'+''.join('\\x%02x'%b for b in buf)+'"'
    print(f'pub fn test_space_{name}() -> u32:\n\tfacets no_gc\n\treturn game_space_run_trace(data: {literal}, linear: {str(name.startswith("seeded")).lower()}, grouped: true)')
