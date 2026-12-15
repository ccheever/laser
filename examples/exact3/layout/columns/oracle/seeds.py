"""One independent fault per run. A compiler failure never counts."""
SEEDS = {
    'admission': ('(flags&15)==9', '(flags&15)==8'),
    'gap': ('return as_i32(raw)\n\n@export_abi\nfn lc_count', 'return as_i32(raw)+1\n\n@export_abi\nfn lc_count'),
    'tracks': ('if frame.rtl: return lu_sub', 'if not frame.rtl: return lu_sub'),
    'intrinsic': ('result[0]=lo', 'result[0]=lo+1'),
    'balance': ('if cut.violates and more: frame.broken=true', 'if cut.violates and more: frame.broken=false'),
    'reach': ('violates: false,reach: end', 'violates: false,reach: end+1'),
    'edge': ('if own>rule: rule=own', 'if own>rule: rule=0'),
    'leading': ('or not lc_leaf(boxes)', 'or lc_leaf(boxes) or not lc_leaf(boxes)'),
    'codec': ('if i==0: v=at.column', 'if i==0: v=at.column+1'),
    'crossing': ('if f.position==1 and (f.insets&15)!=15: return 112', 'if f.position==1 and (f.insets&15)!=15: return 113'),
    'retention': ('frame.retained+=n','frame.retained+=n+1'),
    'position': ('frame.parts+=1','frame.parts+=2'),
    'static': ('e.anchor=places.len\n\t\t\t\tframe.anchors+=1','e.anchor=places.len\n\t\t\t\tframe.anchors+=2'),
    'scope': ('if root.lines: return 148','if root.lines: return 147'),
    'credit': ('credit[1]=budget.spent','credit[1]=budget.spent+1'),
    'publication': ('frame.phase=7\n\treturn 2','frame.phase=7\n\treturn 1'),
}
