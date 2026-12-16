"""Add observers at call sites in scratch. Leave stock and integrated tests alone."""
import re


def fixture(d, entry):
    if entry=="engine_links":
        body=(d/"stock/motion/src/engine/links.rs").read_text()
        tables=[]
        for mode in ("ALL","SETTLE"):
            init=body.split("pub const "+mode+": EngineLinks = EngineLinks {")[1].split("};")[0]
            labels=re.findall(r"^        (\w+): (.*),$",init,re.M)
            assert len(labels)==28
            tags=[]
            for method,value in labels[1:]:
                if value=="Engine::"+method+"_full": tag=0
                elif value=="settle_observe": tag=1
                elif value=="settle_advance": tag=2
                else:
                    answer=value.rsplit("|",1)[1].strip()
                    tag={"None":3,"{}":4,"Ok(())":5,"Ok(engine.now)":6,"Ok(None)":7,"Ok(false)":8,"false":9}[answer]
                tags.append(tag)
            tables.append("&"+str(tags))
        (d/"engine_routes.rs").write_text("["+",".join(tables)+"]")
        return
    if entry=="color":
        # Include every inline input verbatim, including lists of bad forms.
        import json
        inputs=[]
        for name in ("color","color/css"):
            body=(d/"stock/motion/src"/(name+".rs")).read_text().split("#[cfg(test)]")[1]
            inputs.extend(re.findall(r'"([^"\n]*)"',body))
        assert len(inputs)>100
        (d/"paint_cases.rs").write_text("const INPUTS:&[&str]=&"+json.dumps(inputs,ensure_ascii=False)+";")
        return
    if entry=="transition":
        import json
        root=d/"stock/motion"
        inputs=[]
        for path in [root/"src/parse.rs", *sorted((root/"tests").rglob("*.rs"))]:
            inputs.extend(re.findall(r'Transitions::parse\(\s*"([^"\\]*)"',path.read_text()))
        assert len(inputs)>25
        bounded=(root/"tests/bounded_motion_1209.rs").read_text()
        selectors=re.findall(r'TransitionProperty::from_name\("([^"]*)"\)',bounded)
        assert len(selectors)==8
        (d/"bounded_inputs.rs").write_text(json.dumps(selectors))
        (d/"transition_inputs.rs").write_text("&"+json.dumps(inputs,ensure_ascii=False))
        return
    if entry=="parse":
        body=(d/"stock/motion/src/parse.rs").read_text().split("#[cfg(test)]")[1]
        names=re.findall(r"#\[test\]\s+fn (\w+)\(",body)
        assert len(names)==body.count("#[test]")>0
        body=body.replace("#[test]","").replace("Transitions::parse(","crate::observe(")
        actions="".join(n+"();\n" for n in names)
        (d/"parse_cases.rs").write_text(body[:body.rindex("}")]+"pub fn run(){\n"+actions+"}\n}\n")
        return
    if entry=="animation_parse":
        root=d/"stock/motion"
        cases=(root/"src/animation/tests.rs").read_text()
        easing=(root/"tests/it/easing.rs").read_text()
        cases+="\n#[test]\n"+easing[easing.index("fn steps_takes_at_most_two_arguments"):]
        names=re.findall(r"#\[test\]\s+fn (\w+)\(",cases)
        assert len(names)==cases.count("#[test]")>0
        cases=cases.replace("#[test]","").replace("Animations::parse(","observe_list(")
        cases=cases.replace("Keyframes::parse(","observe_frames(").replace(".set_longhand(",".capture_field(")
        cases=cases.replace("Slots::default()", "CaptureSlots::default()").replace("is_easing(","capture_easing(")
        (d/"animation_parse_cases.rs").write_text("mod cases {\n"+cases+
            "\npub fn run(){\n"+"".join(n+"();\n" for n in names)+"}\n}\n")
        return
    if entry=="animation":
        root=d/"stock/motion"
        private=(root/"src/animation/tests.rs").read_text()
        private=private[:private.index("fn font_rows_parse_and_write_back_as_css")].rsplit("#[test]",1)[0]
        chrome=(root/"tests/it/animation.rs").read_text()
        chrome=chrome[chrome.index("fn samples_match_chrome"):chrome.index("fn a_drag_timeline_holds_its_consumer")].rsplit("#[test]",1)[0]
        scheduler=(root/"tests/it/schedule.rs").read_text()
        scheduler=scheduler[scheduler.index("fn animation("):scheduler.index("fn retargeting_and_competing_plays")].rsplit("#[test]",1)[0]
        main=(root/"tests/it/main.rs").read_text()
        cases=private+"\n#[test]\n"+chrome+"\n"+scheduler
        names=re.findall(r"#\[test\]\s+fn (\w+)\(",cases)
        assert len(names)==cases.count("#[test]")>0,names
        cases=cases.replace("#[test]","").replace(".sample(",".capture(").replace(".next_change(",".capture_next(")
        (d/"animation_cases.rs").write_text(main[main.index("pub fn keyframed"):]+"\nmod cases {\n"+cases+
        "\npub fn run(){\n"+"".join(n+"();\n" for n in names)+"}\n}\n")
        return
    if entry=="path":
        source=(d/"stock/motion/src/path.rs").read_text()
        tests=source.split("#[cfg(test)]",1)[1]
        tests=tests.replace("#[test]", "").replace("fn matched_paths_move_number_by_number_and_arc_flags_flip_half_way()", "pub fn run_cases()")
        tests=tests.replace(".interpolable(", ".capture_match(").replace(".lerp(", ".capture_lerp(")
        assert "pub fn run_cases()" in tests
        (d/"path_cases.rs").write_text(tests)
        return
    if entry not in ("easing", "spring", "uikit"):
        return
    path = d / "stock/motion/tests/it" / (entry+".rs")
    test = path.read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)\(", test)
    assert len(names)==test.count("#[test]")>0
    if entry=="uikit":
        test=test.replace("uikit::{self, Branch", "uikit::{Branch")
        test=test.replace("../fixtures/", "stock/motion/tests/fixtures/")
    if entry=="spring":
        test = test.replace(".sample(", ".capture_sample(")
        test = test.replace(".settle_time(", ".capture_settle_time(")
        test = test.replace("keyframes(&", "capture_frames(&")
    test = test.replace("#[test]", "").replace(".progress(", ".capture_progress(")
    test = test.replace(".validate()", ".capture_validate()")
    # Avoid inner module comments in the include! expansion.
    test = test.replace("//!", "//")
    (d/"cases.rs").write_text(test+"\nfn run_cases() {\n"+"".join(n+"();\n" for n in names)+"}\n")


def declarations(original, names, constants=()):
    """Copy documented public records, enums and constants with no Rust impls."""
    parts=[]
    for name in names:
        decl=re.search(r"^pub (?:struct|enum) "+name+r" \{.*?^\}",original,re.M|re.S)
        start=original.rindex("\n\n",0,decl.start())
        parts.append(original[start:decl.end()])
    for name in constants:
        decl=re.search(r"^pub const "+name+r": .*?;",original,re.M)
        start=original.rindex("\n\n",0,decl.start())
        parts.append(original[start:decl.end()])
    result="\n".join(parts)
    assert "fn " not in result
    return result
