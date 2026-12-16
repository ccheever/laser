"""Reject ignored binding results in the library built by the pinned rustc.

This is a local use check, complementary to the runtime result substitutions.
An unwrap, debug name or wildcard assignment alone does not consume the value.
"""
from pathlib import Path
import re

def inspect(mir,bindings):
    exports=set(re.findall(r'^pub fn (g2_\w+)\(',bindings,re.M))
    helpers={'g2_parallax_check','g2_encode_y','g2_format','g2_size_valid','g2_flat_size'}
    constants={'g2_band','g2_kind','g2_quad','g2_payload_size'}
    external={'g2_arrival_next','g2_arrival_end','g2_particle_page','g2_lantern','g2_layered','g2_text_layout_hash','g2_hash_line',
              'g2_picture_assets','g2_picture_boot','g2_picture_next','g2_picture_page','g2_picture_result','g2_frame_packet','g2_packet_size',
              'g2_refuse','g2_delivery_count'}
    expected=exports-helpers-constants-external
    sites=read_calls(mir,exports)
    assert sites and set(sites)==expected,('library binding set changed',expected^set(sites))
    return dict(calls=len(sites),bindings=len(set(sites)))

def read_calls(mir,exports):
    sites=[]
    for fn in re.split(r'^fn ',mir,flags=re.M)[1:]:
        fn=fn.split('\n}',1)[0]
        if 'LaserError' not in fn: continue
        caller=fn.splitlines()[0].split('(')[0]
        for call in re.finditer(r'^        (_\d+) = (?:\w+::)*(g2_\w+)\(.*? -> \[return:',fn,re.M):
            result,name=call.groups()
            if name not in exports: continue
            unwrap=re.search(r'^        (_\d+) = [^\n]*::unwrap\(move '+result+r'\) ->',fn,re.M)
            assert unwrap,('unconsumed binding',caller,name)
            value=unwrap[1]
            # _0 is the function return place. All other scalar results
            # must feed an operation (including a branch or a projection).
            use=r'\b(?:move|copy) (?:\(+)?'+value+r'\b|&(?:mut )?'+value+r'\b'
            # A sink such as black_box preserves evaluation but does not
            # establish that the wrapper passed the answer to its caller.
            # Keep the other uses, including independent output projections.
            meaningful='\n'.join(line for line in fn.splitlines()
                                 if not re.search(r'\bblack_box(?:::[^ (]*)?\(',line))
            assert value=='_0' or re.search(use,meaningful),('discarded K answer',caller,name)
            sites.append(name)
    return sites

def check(run,game,work):
    path=work/'overlay.mir'
    run('cargo','rustc','--offline','--locked','-p','exact-game-2d','--lib','--',
        '--emit=mir='+str(path),'-Copt-level=0',cwd=game)
    return inspect(path.read_text(),(work/'abi/g2.rs').read_text())
