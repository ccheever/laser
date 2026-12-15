EDITS = {
    "clock_limit": ("now>9007199254740991.0", "now>=9007199254740991.0"),
    "negative_delta": ("step<=0.0: step=0.0", "step==0.0: step=0.0"),
    "finite": ("if not cp_session_finite(delta): return 3", "if not cp_session_finite(delta): return 4"),
    "launch": ("now>=0.0 and now<=", "now>0.0 and now<="),
    "column": ("if not column: return 2", "if not column: return 1"),
    "mount": ("(selection&4)!=0 and needs", "(selection&4)!=0 or needs"),
    "generation": ("if pair.parent==parent:", "if as_u32(pair.parent)==as_u32(parent):"),
    "detach": ("anchors[i]=last", "anchors[i]=pair"),
    "replace": ("if i<n: anchors[i]=updated", "if i<n: anchors[i]=anchors.at(i)"),
}
