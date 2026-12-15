from run import suite,workspace
def bypass(label,link):
    p=workspace(label)/"layout/block/src/lib.rs"
    original=p.read_text()
    result={}
    tests=[("frame_call","return [0;16];","the_same_block_flex_and_grid_documents_have_identical_fragments_and_charges"),
           ("advance","if input[0]==25{let mut d=[0;16];d[0]=14;return d;}","immutable_store_visits_are_linear_across_nested_layout_questions"),
           ("admission","if input[0]==10{return [0;16];}","immutable_store_supplies_a_measured_leaf_and_rejects_an_unsupported_descendant")]
    for name,patch,test in tests:
        result[name]={}
        for skip in ("false","true"):
            bad=bool(link) and skip=="true"
            if bad:
                i=original.index("{",original.index("fn frame_call("))+1
                p.write_text(original[:i]+patch+original[i:])
            stats,output=suite(label,"block",link,["--test","tree_stores",test],expect_failure=bad)
            if bad:assert b"panicked at" in output
            assert stats["passed"]+stats["failed"]==1
            result[name][skip]=stats["passed"]
        if link:p.write_text(original)
    return result
