from run import suite,workspace
def bypass(label,link):
    root=workspace(label)/"layout"
    entries=[("align","block/src/content_alignment.rs",["--lib","a_repeated_translation_exceeds_one_visit_per_record"]),
             ("lb_scroll","api/src/scroll.rs",["--test","scroll_containers","posted_gutters_leave_the_border_box_and_resize_the_scrollport"])]
    result={}
    for name,file,selection in entries:
        p=root/file
        original=p.read_text()
        result[name]={}
        for skip in ("false","true"):
            bad=bool(link) and skip=="true"
            if bad:
                at=original.index("{",original.index("fn "+name+"("))+1
                p.write_text(original[:at]+"return [0;16];"+original[at:])
            stats,output=suite(label,"block",link,selection,expect_failure=bad)
            if bad:assert b"panicked at" in output
            assert stats["passed"]+stats["failed"]==1
            result[name][skip]=stats["passed"]
        if link:p.write_text(original)
    return result
