from run import suite,workspace

def bypass(label,link):
    root=workspace(label)/"layout/block/src"
    p=root/"lib.rs"
    code=p.read_text()
    result={}
    for binary,case in [
        ("paid_by_use","block_flow_without_inline_refuses_a_paragraph_by_name"),
        ("paid_by_use","block_flow_without_places_refuses_a_positioned_box_before_text_by_name"),
        ("grid_contributions","fixed_track_cap_preserves_a_definite_item_contribution"),
        ("wrapped_flex","a_non_stretched_wrapping_item_fits_its_resolved_main_size")]:
        result[case]={}
        for skip in ("false","true"):
            bad=bool(link) and skip=="true"
            if bad:
                i=code.index("{",code.index("fn frame_call("))+1
                p.write_text(code[:i]+"return [0;16];"+code[i:])
            stats,log=suite(label,"block",link,["--test",binary,case],expect_failure=bad)
            if bad:
                assert b"panicked at" in log
                p.write_text(code)
            assert stats["passed"]+stats["failed"]==1
            result[case][skip]=stats["passed"]
    return result
