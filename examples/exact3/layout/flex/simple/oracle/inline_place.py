from rules import change

def wire(s,replace,base):
    start=s.index("    // Pass 4:")
    i=s.index("            let final_cross =",start)
    j=s.index("                let reused = if cold.has_patched",i)
    if replace:
        t=(base/"adapter/place.rs").read_text()
        s=change(s,"(!it.is_leaf() && it.child_display == Display::Block).then_some(ZERO)","(p[15]!=0).then_some(ZERO)")
    else:
        t="""let mut p=InlineTrace(17,i_place(it,m,line,idx,main_cursor,auto_idx,s,inner,tree.style(it.node),calc),vec![0]);
"""+s[i:j]
        t=change(t,"            let (child_id, child_overflow, child_bl, child_proof)","""
            let [lo,hi]=i_wide(main_cursor);
            p.2=vec![2,w.raw() as u32,h.raw() as u32,flow_offset.x.raw() as u32,flow_offset.y.raw() as u32,
                offset.x.raw() as u32,offset.y.raw() as u32,lo,hi,auto_idx as u32];
            let (child_id, child_overflow, child_bl, child_proof)""")
        t=change(t,"(it.stretch() && !unchanged_ratio).then_some(final_cross)","{let v=(it.stretch() && !unchanged_ratio).then_some(final_cross);p.2[0]=1;p.2.extend([main_border.raw() as u32,i_opt(v)]);v}")
        t+="""p.2.extend([child_baseline.is_some() as u32,raw(child_baseline),cproof as u32,(!it.is_leaf()&&it.child_display==Display::Block) as u32]);
"""
    return s[:i]+t+s[j:]
