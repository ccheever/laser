from run import suite,workspace

def bypass(label,link):
    root=workspace(label)/"layout"
    result={}
    chain="immutable_store_visits_are_linear_across_nested_layout_questions"
    posted="immutable_store_supplies_a_measured_leaf_and_rejects_an_unsupported_descendant"
    lib="block/src/lib.rs"
    tests=[
        ("frame_call",lib,"frame_call","return [0;16];","the_same_block_flex_and_grid_documents_have_identical_fragments_and_charges"),
        ("advance",lib,"frame_call","if input[0]==25{let mut d=[0;16];d[0]=14;return d;}",chain),
        ("admission",lib,"frame_call","if input[0]==10{return [0;16];}",chain),
        ("posted","api/src/leaf.rs","frame_bridge","return [0;16];",posted),
        ("keyword","api/src/style/admission.rs","frame_bridge","let mut d=[0;16];d[0]=1;return d;",posted),
    ]
    for name,file,entry,patch,test in tests:
        p=root/file
        original=p.read_text()
        result[name]={}
        for skip in ("false","true"):
            bad=bool(link) and skip=="true"
            if bad:
                i=original.index("{",original.index("fn "+entry+"("))+1
                p.write_text(original[:i]+patch+original[i:])
            stats,output=suite(label,"block",link,["--test","tree_stores",test],expect_failure=bad)
            if bad:assert b"panicked at" in output
            assert stats["passed"]+stats["failed"]==1
            result[name][skip]=stats["passed"]
        if link:p.write_text(original)
    return result
