from pathlib import Path
from replay import execute

changes={
    'container': (' or text or leaf:', ' or leaf:'),
    'container leaf': (' or text or leaf:', ' or text:'),
    'child leaf': (' or leaf or s.mode', ' or s.mode'),
    'column count': ('count: has_count,width: has_width,replaced:) or text', 'count: false,width: has_width,replaced:) or text'),
    'column width': ('count: has_count,width: has_width,replaced:) or text', 'count: has_count,width: false,replaced:) or text'),
    'flow root': (' and display!=LA_DISPLAY_FLOW_ROOT and display!=LA_DISPLAY_INLINE_BLOCK',' and display!=LA_DISPLAY_INLINE_BLOCK'),
    'clear': ('clear!=LA_CLEAR_SIDE_NONE or ',''),
    'sticky': ('position==LA_POSITION_STICKY or ',''),
    'hidden': ('display==LA_DISPLAY_NONE or ',''),
    'positioned': ('lb_positioned(position) or ',''),
    'float': (' or float_side!=LA_FLOAT_SIDE_NONE:',':'),
    'ratio': ('if text or s.has_ratio:', 'if text:'),
    'minimum': (' and not lb_zero_px(s.minimum.second):', ':'),
    'maximum': ('if s.maximum.second.tag!=LA_LENGTH_VALUE_AUTO:', 'if s.maximum.second.tag==LA_LENGTH_VALUE_AUTO:'),
    'padding': ('return lb_trim_px(lb_length_side(s: s.padding,i: as_u32(indices.block_start))) and ', 'return '),
    'pixel domain': ('v.word<0x7f800000','v.word<0x7f800001'),
    'invalid length': ('status: LB_TRIM_INVALID','status: LB_TRIM_LAYOUT'),
    'skip mode': (' or s.mode!=state[2]:',':'),
    'separate': ('if lb_separate(display:', 'if false and lb_separate(display:'),
    'direction': ('state[8]=count-1-cursor','state[8]=cursor'),
    'near edge': ('let near=state[10]', 'let near=state[11]'),
    'far edge': ('let side=state[11]', 'let side=state[10]'),
    'cut': ('state[5]=limit','state[5]=state[5]'),
    'collapse': ('if state[p+4]==0:', 'if state[p+4]!=0:'),
    'second end': ('or state[1]!=2:', 'or state[1]==2:'),
    'generation': ('buf[p+1]=edge.generation','buf[p+1]=edge.generation+1'),
    'refusal': ('if status==LB_TRIM_PUBLISH:', 'if status!=LB_TRIM_CHILD:'),
    'stale child': ('or row.read_u32_le(8)!=state[8]:', ':'),
    'short loan': ('if need<32: return 32','if need<32: return 33'),
}


def mutations(source,cases,tests,private):
    picked=[case for case in cases if case[4]==2 and len(case)<5500]
    picked+= [case for case in cases if case[4]==1 and 6500<len(case)<10000]
    picked+= [case for case in cases if case[4]==0 and case[12]==0][:5]
    code,n=tests(picked)
    result={}
    implementation=Path("geometry/trim.lsrk").read_text().split("\n",1)[1]
    assert source.count(implementation)==1
    for name,(old,new) in changes.items():
        assert implementation.count(old)==1, (name,implementation.count(old))
        print(name,flush=True)
        r=execute("trimchange",source.replace(implementation,implementation.replace(old,new))+code+private,n+1,True)
        result[name]=dict(before=old,after=new,failed=r["failed"])
    return result
