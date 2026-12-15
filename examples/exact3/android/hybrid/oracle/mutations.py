"""Directed behavioral faults, separate from the mechanical kmutate sweep."""
import subprocess

FAULTS = [
    ("traits", "AH_CONTENT_MASK: u32=63", "AH_CONTENT_MASK: u32=31"),
    ("traits", "if secure:", "if not secure:"),
    ("traits", "dst[8]=h.placeholder_color", "dst[8]=0"),
    ("utf16", "x>0xdbff", "x>=0xdbff"),
    ("utf16", "if low<0xdc00", "if low<=0xdc00"),
    ("utf16", "0x10000+", "0x10001+"),
    ("utf16", "if x>=2048", "if x>2048"),
    ("hints", "if rows[at]<node:", "if false:"),
    ("hints", "if rows.len%11!=0", "if rows.len%11==0"),
    ("hints", "if native and not seed_drop", "if native"),
    ("hints", "if dark: rgba=rows[at+10]", "if dark: rgba=rows[at+9]"),
    ("hints", "if dynamic: color=argb", "if dynamic and argb!=0: color=argb"),
    ("hints", "if dst.len<9", "if dst.len<=9"),
    ("reconcile", "if state.len!=8", "if state.len<8"),
    ("reconcile", "if not ah_fields_valid(text)", "if false"),
    ("reconcile", "==0xffffffffffffffff", "==0xfffffffffffffffe"),
    ("reconcile", "value.len>applied.len", "value.len>=applied.len"),
    ("reconcile", "if not changed: return 0", "if not changed: return 1"),
    ("reconcile", "st.composing!=0", "st.composing==0"),
    ("reconcile", "st.engine_edit_queued!=0", "st.engine_edit_queued==0"),
    ("reconcile", "st.pending_text_posts>0", "st.pending_text_posts>1"),
    ("reconcile", "st.has_pending=0", "st.has_pending=1"),
    ("reconcile", "if op!=4", "if op==4"),
]


def directed(work, laser):
    refused = []
    for name, old, new in FAULTS:
        path = work / (name+".lsrk")
        source = path.read_text()
        assert source.count(old)==1, old
        try:
            path.write_text(source.replace(old, new))
            p = subprocess.run([laser, "test", "replay.lsrk"], cwd=work, text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            (work / f"fault_{len(refused)}.log").write_text(p.stdout)
            if p.returncode==0 or "FAIL test_ah_" not in p.stdout:
                raise RuntimeError(f"unconfirmed mutation {old!r} in {name}: {p.stdout[:800]}")
            refused.append([name, old, new])
            print("replay refused", name, old, flush=True)
        finally:
            path.write_text(source)
    return refused
