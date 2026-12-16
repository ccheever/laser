"""Install the staging driver and the range and component projections in scratch."""
from pathlib import Path


def syntax_image():
    import runpy
    return runpy.run_path("oracle/adapter/structure.py")["structure"]()


def writer(text):
    return text[:text.index("pub(crate) struct Staged")].replace("path::{Path, PathBuf}", "path::Path")+Path("oracle/adapter/writer.rs").read_text()


def install(tree):
    path=tree/"session/src/edit_stage.rs"
    path.write_text(writer(path.read_text()))
    path=tree/"session/src/edit.rs"
    edited=publication(ranges(path.read_text()),True)
    edited=edited[:edited.index("fn apply_to(")]+Path("oracle/adapter/apply.rs").read_text()+edited[edited.index("fn expectation_refusal("):]
    edited=edited[:edited.index("fn expectation_refusal(")]+Path("oracle/adapter/spelling.rs").read_text()+edited[edited.index("use ses_bindings as k;"):]
    edited=edited[:edited.index("fn literal(")]+Path("oracle/adapter/value.rs").read_text()+Path("oracle/adapter/css.rs").read_text()+edited[edited.index("/// Replay an already admitted edit"): ]
    edited=edited[:edited.index("impl Refusal {")]+Path("oracle/adapter/notice.rs").read_text()+edited[edited.index("pub(crate) struct SelectedSite"): ]
    site=Path("oracle/adapter/site_input.rs").read_text()+Path("oracle/adapter/site.rs").read_text()
    edited=edited[:edited.index("pub(crate) fn selected_site(")]+site+edited[edited.index("/// A checked edit of one source file"):]
    edited=edited[:edited.index("pub(crate) fn check_target<")]+Path("oracle/adapter/preflight.rs").read_text()+edited[edited.index("/// Resolve one authored element"): ]
    edited=edited[:edited.index("fn locate_in_with<")]+Path("oracle/adapter/open.rs").read_text()+Path("oracle/adapter/locate.rs").read_text()+edited[edited.index("impl Edit {"):]
    edited=edited[:edited.index("/// Replay an already admitted edit")]+Path("oracle/adapter/recorded.rs").read_text()+edited[edited.index("fn nodes("):]
    walk=Path("oracle/adapter/node_table.rs").read_text()+Path("oracle/adapter/walk.rs").read_text()
    edited=edited[:edited.index("fn nodes(")]+walk+edited[edited.index("struct Target {"):]
    target=Path("oracle/adapter/expression.rs").read_text()+Path("oracle/adapter/target.rs").read_text()
    edited=edited[:edited.index("impl Targets {")]+target+edited[edited.index("type SourceFiles"):]
    start=edited.index("type SourceFiles")
    edited=edited[:start]+Path("oracle/adapter/files.rs").read_text()+edited[edited.index("\n",start):]
    edited=edited[:edited.index("pub fn restored_token_value(")]+Path("oracle/adapter/restore.rs").read_text()+edited[edited.index("/// Keep the compiler's repair."):]
    edited=(edited[:edited.index("/// Keep the compiler's repair.")]+Path("oracle/adapter/failure.rs").read_text()
            +edited[edited.index('#[path = "edit_stage.rs"]'):])
    removal=Path("oracle/adapter/removal_input.rs").read_text()+Path("oracle/adapter/removal.rs").read_text()
    driver=Path("oracle/adapter/header.rs").read_text()+removal+syntax_image()+Path("oracle/adapter/proof.rs").read_text()
    path.write_text(edited[:edited.index("fn header_end(")]+driver+edited[edited.index("/// Check an entry-file edit"):])
    path=tree/"session/src/edit_component.rs"
    src=path.read_text()
    src=src[:src.index("fn same_start(")]+src[src.index("pub(super) struct Compiled"):]
    src=(src[:src.index("    fn nodes_at<")]+Path("oracle/adapter/nodes.rs").read_text()
         +Path("oracle/adapter/code.rs").read_text()+"}\n"+src[src.index("/// The compiler identifies which state"):])
    projection="".join(Path("oracle/adapter",name+".rs").read_text() for name in ("plan","domains_input","domains","calls","views","static_id","exclusion","theme","style","literal_input","literal","candidate_input","component_targets","arg_input","argument"))
    path.write_text(src[:src.index("/// The compiler identifies which state")]+projection+src[src.index("#[cfg(test)]"):])


def private(tree):
    text=(tree/"session/src/edit.rs").read_text()
    start=text.index("fn offset(")
    splice=text[text.index("    let after = format!(\"{}{replacement}"):].splitlines()[0]
    return (text[start:text.index("fn element_attrs(",start)]
            +"fn splice(text:&str,cut:Range<usize>,replacement:&str)->String{\n"+splice+"\n    after\n}\n")


def prepare(tree):
    prepare_calls(tree)
    prepare_choice(tree)
    prepare_proof(tree)
    prepare_publication(tree)
    examples=tree/"session/examples"
    (examples/"edit_private.rs").write_text(private(tree))
    parent=(tree/"session/src/edit.rs").read_text()
    (examples/"edit_refusal.rs").write_text(parent[parent.index("#[derive(Clone, Debug, PartialEq, Eq)]"):parent.index("impl Refusal {")])
    (examples/"stock_notice.rs").write_text(parent[parent.index("impl Refusal {"):parent.index("pub(crate) struct SelectedSite")])
    (examples/"notice_cases.rs").write_text(Path("oracle/notice_cases.rs").read_text())
    (examples/"notice_adapter.rs").write_text(Path("oracle/adapter/notice.rs").read_text())
    lib=(tree/"session/src/lib.rs").read_text()
    (examples/"site_digest.rs").write_text(lib[lib.index("pub(crate) fn digest("):lib.index("pub enum Started")])
    (examples/"site_types.rs").write_text(parent[parent.index("pub(crate) struct SelectedSite"):parent.index("pub(crate) fn selected_site(")])
    (examples/"stock_site.rs").write_text(parent[parent.index("pub(crate) fn selected_site("):parent.index("/// A checked edit of one source file")])
    site_input=Path("oracle/adapter/site_input.rs").read_text()
    (examples/"site_input.rs").write_text(site_input.replace("    fn references(", "    #[cfg(adapted)]\n    fn references("))
    (examples/"site_adapter.rs").write_text(Path("oracle/adapter/site.rs").read_text())
    (examples/"site_cases.rs").write_text(Path("oracle/site_cases.rs").read_text())
    (examples/"compiler.rs").write_text(Path("oracle/compiler.rs").read_text())
    (examples/"ranges.rs").write_text(Path("oracle/ranges.rs").read_text())


def ranges(text):
    start=text.index("fn offset(")
    splice=text[text.index("    let after = format!(\"{}{replacement}"):].splitlines()[0]
    replacement="use ses_bindings as k;\n"+Path("oracle/adapter/lines.rs").read_text()
    return (text[:start]+replacement+text[text.index("fn header_end(",start):]).replace(
        splice,"    let after = splice(text, cut.clone(), &replacement);",1)


def prepare_calls(tree):
    examples=tree/"session/examples"
    parent=(tree/"session/src/edit.rs").read_text()
    source=(tree/"session/src/edit_component.rs").read_text()
    helpers=Path("oracle/adapter/node_table.rs").read_text()
    helpers+="#[cfg(not(adapted))]\n"+parent[parent.index("fn nodes("):parent.index("struct Target {")]
    helpers+="#[cfg(adapted)]\n"+Path("oracle/adapter/walk.rs").read_text()
    helpers+=Path("oracle/walk_cases.rs").read_text()
    insertion=next(line.strip() for line in parent.splitlines() if "files.insert(path.to_owned(), (before, file))" in line)
    helpers+=Path("oracle/rank_cases.rs").read_text().replace("// SOURCE_INSERT",insertion)
    helpers+="#[cfg(not(adapted))]\n"+parent[parent.index("type SourceFiles"):parent.index("fn apply_to(")]
    helpers+='#[cfg(adapted)]\ninclude!("source_loans.rs");\n'
    (examples/"source_loans.rs").write_text(Path("oracle/adapter/files.rs").read_text())
    helpers+="fn fixture(count:usize)->String {\n"
    helpers+=source[source.index("            let mut source ="):source.index("            std::fs::write(&path,")]
    helpers+="    source\n}\n"
    (examples/"fixture.rs").write_text(helpers)
    (examples/"component.rs").write_text(Path("oracle/component.rs").read_text())
    (examples/"stock_instruction.rs").write_text(source[source.index("fn single_value("):source.index("pub(super) struct Calls")])
    (examples/"generate.rs").write_text(Path("oracle/generate.rs").read_text())
    (examples/"header_probe.rs").write_text(Path("oracle/adapter/header.rs").read_text())
    compiled=source[source.index("pub(super) struct Compiled"):source.index("impl Compiled",source.index("pub(super) struct Compiled"))]
    (examples/"compiled.rs").write_text(compiled)
    original=source[source.index("fn single_value("):source.index("#[cfg(test)]")]
    original+=source[source.index("fn same_start("):source.index("impl Compiled")]
    original+="impl Compiled<'_> {\n"+source[source.index("    fn nodes_at<"):source.index("    fn value_instruction(")]
    original+=source[source.index("    fn value_instruction("):source.index("    pub(super) fn literal(")]+"}\n"
    original+=source[source.index("/// The compiler identifies which state"):source.index("fn single_value(")]
    tests=(tree/"session/src/edit_tests.rs").read_text()
    start=tests.index("    let base =",tests.index("fn seeded_computed_test_ids_refuse_only_possible_collisions("))
    body=tests[start:tests.index("    let mut failures =",start)]
    (examples/"slot_sources.rs").write_text("fn slot_sources() -> [(&'static str, String,Option<i32>);9] {\n"+body+"    cases\n}\n")
    (examples/"domain_inputs.rs").write_text(Path("oracle/adapter/domains_input.rs").read_text())
    reference="impl Compiled<'_> {\n"+source[source.index("    fn reads_style_name("):source.index("/// The compiler identifies which state")]
    (examples/"stock_style.rs").write_text(reference)
    original+=reference
    original+=parent[parent.index("fn may_name("):parent.index("type SourceFiles")]
    original+="impl Compiled<'_> {\n"+source[source.index("    pub(super) fn component_targets("):source.index("    pub(super) fn argument_edit(")]+"}\n"
    (examples/"candidate_input.rs").write_text(Path("oracle/adapter/candidate_input.rs").read_text())
    trial=tests[tests.index("fn compiled_prop_edits_only_rewrite_the_addressed_use()"):]
    body=trial[trial.index("    for body in ["):trial.index("        std::fs::write(&path, &src)")]
    targets=Path("oracle/target_cases.rs").read_text()
    targets=targets.replace("    for (source, ids) in programs {",body+'        programs.push((src,vec!["a","b","absent"]));\n    }\n    for (source, ids) in programs {')
    for name in ("derived_component_ids_do_not_shadow_an_unrelated_literal", "a_computed_component_id_names_its_argument_and_the_whole_call"):
        program=tests[tests.index("fn "+name+"()"):]
        code=program[program.index("    let source = r#"):program.index("    std::fs::write(")]
        targets=targets.replace("    for (source, ids) in programs {",code+'    programs.push((source.to_owned(),vec!["save","a","b","badge-b"]));\n    for (source, ids) in programs {')
    (examples/"target_cases.rs").write_text(targets)
    original+="impl Compiled<'_> {\n"+source[source.index("    pub(super) fn literal("):source.index("    fn reads_style_name(")]+"}\n"
    section=tests[tests.index("fn seeded_compiler_readers_cannot_be_replaced_as_literals()"):]
    design=section[section.index("    fs::write("):section.index("    let mut failures =")]
    rows=section[section.index("    for (property, authored, next, bound)"):section.index("        if let Err(error)")]
    literal=Path("oracle/literal.rs").read_text()
    literal+="fn literal_cases(){use std::fs;let dir=tempfile::tempdir().unwrap();let app=dir.path();\n"
    literal+=design+rows+"        let _=(next,bound);literal_case(&entry,&source,property);\n    }\n}\n"
    (examples/"literal.rs").write_text(literal)
    arg=Path("oracle/arg_cases.rs").read_text()
    arg+="fn argument_cases(){\n"+body
    arg+='        unavailable_cases(&src);\n'
    arg+='        argument_case(&src,"opacity",Some("0.75"),Some("0.5"));\n'
    arg+='        argument_case(&src,"testId",Some("c"),None);\n'
    arg+='        argument_case(&src,"testId",Some("c"),Some("old"));\n'
    arg+='        argument_case(&src,"width",Some("2"),None);\n    }\n'
    section=tests[tests.index("fn signed_component_argument_is_replaced_and_proved_whole()"):]
    arg+=section[section.index("    for (old, new)"):section.index("        std::fs::write(&path, &source)")]
    arg+='        argument_case(&source,"margin-top",Some(new),Some(old));\n    }\n'
    for test,suffix in [
        ("removing_a_computed_style_names_that_it_reads_no_single_argument",'argument_case(src,"opacity",None,None);argument_case(src,"margin-top",None,None);'),
        ("computed_component_arguments_refuse_at_their_use",'argument_case(src,"opacity",Some("0.75"),None);'),
    ]:
        section=tests[tests.index("fn "+test+"()"):]
        arg+=section[section.index("    let src ="):section.index("    std::fs::write(")]+suffix+"\n"
    typed=tests[tests.index("fn typed_values_refuse_wrong_kinds()"):]
    cases=Path("oracle/value_cases.rs").read_text()
    cases+="fn value_cases(){\n"+typed[typed.index("    for (property, value)"):typed.index("        let refused =")]
    cases+='        value_case(property,value);\n    }\n'
    cases+='    for property in ["opacity","gap","margin-top","color","text-shadow","line-height","font-size","unknown","testId"] {\n'
    cases+='        for value in ["unset"," UniT ","-12.5","3e2","1.00","+.5","-0","0px","2px 6px","red","CanvasText","", "NaN", "1.5em"] {value_case(property,value);}\n    }\n}\n'
    (examples/"value_cases.rs").write_text(cases)
    (examples/"stock_apply.rs").write_text(parent[parent.index("fn apply_to("):parent.index("fn expectation_refusal(")])
    code=Path("oracle/adapter/apply.rs").read_text()
    (examples/"apply_inputs.rs").write_text(code[:code.index("fn edit_apply_text(")]+code[code.index("fn edit_node_words("):code.index("fn apply_to(")])
    (examples/"apply_adapter.rs").write_text(code[code.index("fn edit_apply_text("):code.index("fn edit_node_words(")]+code[code.index("fn apply_to("):])
    stock=parent[parent.index("pub fn apply<'"):parent.index("fn nodes(")]
    stock+=parent[parent.index("impl Targets {"):parent.index("fn may_name(")]
    stock+=parent[parent.index("fn declaration_at("):parent.index("impl Edit {")]
    (examples/"stock_recorded.rs").write_text(stock)
    (examples/"recorded_adapter.rs").write_text(Path("oracle/adapter/recorded.rs").read_text())
    (examples/"recorded_cases.rs").write_text(Path("oracle/recorded_cases.rs").read_text())
    cases=Path("oracle/apply_cases.rs").read_text()
    cases+="fn apply_cases(){\n"
    section=tests[tests.index("fn seeded_two_literal_inverses_restore_each_saved_preimage()"):]
    cases+=section[section.index("    let original ="):section.index("    let set =")]
    cases+='    for v in [Some("16.00"),Some("+.5"),None]{for e in [Some("8.0"),Some("8"),None]{apply_case(original,"gap",v,e);}}\n'
    section=tests[tests.index("fn insertion_and_replacement_preserve_the_authored_header()"):]
    cases+=section[section.index("    let before ="):section.index("    let expected =")]
    first=tests[tests.index("fn seeded_duplicate_literal_test_id_is_ambiguous()"):]
    cases+=first[first.index("    let text ="):first.index("    let result =")]
    cases+="    recorded_cases(text,original,before);\n"
    cases+='    for v in [Some("20px"),None]{for e in [Some(""),Some("8"),None]{apply_case(before,"font-size",v,e);}}\n'
    section=tests[tests.index("fn seeded_insertions_stay_on_the_authored_element()"):]
    cases+=section[section.index("    let cases ="):section.index("        let after = apply(&before")].replace("    let mut failures = Vec::new();","")
    cases+='        let _=label;apply_case(&before,"opacity",Some("0.5"),None);\n    }\n'
    cases+='    for attr in ["opacity=(0.5)","opacity=alpha","opacity=0.5","opacity=alpha+1"]{let text=format!(r#"component App\n  state alpha = 1\n  view\n    text "A" testId="target" {attr}\n"#);apply_case(&text,"opacity",Some("0.75"),None);apply_case(&text,"opacity",None,None);}\n}\n'
    (examples/"apply_cases.rs").write_text(cases)
    (examples/"location_types.rs").write_text(parent[parent.index("pub struct Edit {"):parent.index("fn literal(")])
    (examples/"check_adapter.rs").write_text(parent[parent.index("pub fn check<'"):parent.index("pub(crate) fn check_target<")]+Path("oracle/adapter/preflight.rs").read_text())
    (examples/"stock_check.rs").write_text(parent[parent.index("pub fn check<'"):parent.index("/// Resolve one authored element")])
    (examples/"check_cases.rs").write_text(Path("oracle/check_cases.rs").read_text())
    (examples/"stock_locate.rs").write_text(parent[parent.index("fn locate_in_with<'"):parent.index("fn declaration_at(")])
    (examples/"locate_adapter.rs").write_text(Path("oracle/adapter/open.rs").read_text()+Path("oracle/adapter/locate.rs").read_text())
    outside=parent[parent.index("    if !path.starts_with(&app) {"):parent.index("    let (_, file) = files.get(&path).expect(")]
    locate=Path("oracle/locate_cases.rs").read_text().replace("// STOCK_OUTSIDE",outside)
    locate+="fn location_cases(){\n    outside_cases();\n"
    locate+=first[first.index("    let text ="):first.index("    let result =")]
    locate+='    location_case(text,"target","opacity","0.5","duplicate");\n'
    section=tests[tests.index("fn insertion_and_replacement_preserve_the_authored_header()"):]
    locate+=section[section.index("    let before ="):section.index("    let expected =")]
    locate+='    for kind in ["plain","held","revision","moved","missing","spelling","invalid","overlay"]{location_case(before,"target","font-size","20px",kind); }\n'
    locate+='    location_case("component App\\n  view\\n    text \\"unfinished","id","gap","1","parse");\n'
    section=tests[tests.index("fn seeded_two_literal_inverses_restore_each_saved_preimage()"):]
    locate+=section[section.index("    let original ="):section.index("    let set =")]
    locate+='    location_case(original,"target","gap","16.00","written");\n'
    section=tests[tests.index("fn a_computed_component_id_names_its_argument_and_the_whole_call()"):]
    locate+=section[section.index("    let source = r#"):section.index("    std::fs::write(")]
    locate+='    location_case(source,"b","opacity","0.75","computed");\n'
    locate+=body
    locate+='    before_cases(&src);location_case(&src,"b","opacity","0.75","implicit");\n'
    locate+='    for kind in ["mounted","mounted-call","mounted-revision","mounted-file","mounted-node","mounted-both"]{location_case(&src,"b","opacity","0.75",kind);} }\n'
    (examples/"locate_cases.rs").write_text(locate+"}\n")
    (examples/"arg_cases.rs").write_text(arg+"}\n")
    (examples/"arg_input.rs").write_text(Path("oracle/adapter/arg_input.rs").read_text())
    (examples/"restore_adapter.rs").write_text(Path("oracle/adapter/restore.rs").read_text())
    (examples/"restore_cases.rs").write_text(Path("oracle/restore_cases.rs").read_text())
    (examples/"dials-influence.forma").write_bytes((tree/"forma/tests/corpus/dials-influence.forma").read_bytes())
    (examples/"css_driver.rs").write_text(Path("oracle/adapter/css.rs").read_text())
    (examples/"css_cases.rs").write_text(Path("oracle/css_cases.rs").read_text())
    (examples/"edit_value.rs").write_text(Path("oracle/adapter/value.rs").read_text())
    (examples/"stock_value.rs").write_text(parent[parent.index("fn literal("):parent.index("fn style_text(")])
    helpers='#[cfg(not(adapted))]\ninclude!("stock_value.rs");\n#[cfg(adapted)]\ninclude!("edit_value.rs");\n'
    helpers+='#[cfg(adapted)]\ninclude!("css_driver.rs");\n#[cfg(not(adapted))]\n'+parent[parent.index("fn style_text("):parent.index("/// Replay an already admitted edit")]
    expectation=parent[parent.index("fn expectation_refusal("):parent.index("fn offset(")]
    (examples/"stock_spelling.rs").write_text(expectation)
    (examples/"new_spelling.rs").write_text(Path("oracle/adapter/spelling.rs").read_text())
    helpers+='#[cfg(not(adapted))]\ninclude!("stock_spelling.rs");\n#[cfg(adapted)]\ninclude!("new_spelling.rs");\n'

    helpers+='#[cfg(not(adapted))]\n'+parent[parent.index("fn element_attrs("):parent.index("fn proves_edit(")]
    (examples/"arg_helpers.rs").write_text(helpers)
    stock="use exact_plan::BindingKind;\nimpl Compiled<'_> {\n"+source[source.index("    pub(super) fn argument_edit("):source.index("pub(super) struct Compiled")]
    (examples/"stock_arg.rs").write_text(stock+'include!("edit_private.rs");\ninclude!("stock_proof.rs");\n')
    (examples/"arg_remove.rs").write_text(Path("oracle/adapter/removal_input.rs").read_text()+Path("oracle/adapter/removal.rs").read_text())

    (examples/"literal_input.rs").write_text(Path("oracle/adapter/literal_input.rs").read_text())
    (examples/"derives.rs").write_text(Path("oracle/adapter/plan.rs").read_text().split("fn edit_nodes")[0])

    (examples/"style.rs").write_text(Path("oracle/style.rs").read_text())
    (examples/"theme.rs").write_text(Path("oracle/adapter/theme.rs").read_text())
    (examples/"views.rs").write_text(Path("oracle/adapter/views.rs").read_text())
    keep=parent[parent.index("        targets\n            .computed\n            .retain("):]
    keep=keep[:keep.index("        compiled.component_targets(")]
    (examples/"domains.rs").write_text(Path("oracle/domains.rs").read_text().replace("// STOCK_RETAIN",keep))
    (examples/"stock_calls.rs").write_text(original)
    (examples/"resolution.rs").write_text(Path("oracle/resolution.rs").read_text())

def prepare_choice(tree):
    examples=tree/"session/examples"
    source=(tree/"session/src/edit.rs").read_text()
    graph=(tree/"session/src/authored.rs").read_text()
    types=source[source.index("struct Target {"):source.index("impl Targets {")]
    types+=graph[graph.index("pub(crate) fn test_ids("):graph.index("/// Match the compiler's public identity")]
    (examples/"choice_types.rs").write_text(types)
    (examples/"stock_choice.rs").write_text(source[source.index("impl Targets {"):source.index("type SourceFiles")])
    (examples/"expression.rs").write_text(Path("oracle/adapter/expression.rs").read_text())
    (examples/"choice.rs").write_text(Path("oracle/choice.rs").read_text())

def remove(text):
    return text[text.index("    fn remove(file:"):text.index("    let Ok(mut after) = contract_syntax::parse")]


def prepare_proof(tree):
    examples=tree/"session/examples"
    source=(tree/"session/src/edit.rs").read_text()
    elements=source[source.index("fn offset("):source.index("fn line_start(")]
    helpers=source[source.index("fn element_attrs("):source.index("fn proves_edit(")]
    (examples/"elements.rs").write_text(elements)
    (examples/"syntax_image.rs").write_text(syntax_image())
    (examples/"old_removal.rs").write_text(helpers+remove(source))
    (examples/"removal_input.rs").write_text(Path("oracle/adapter/removal_input.rs").read_text())
    (examples/"new_removal.rs").write_text(Path("oracle/adapter/removal.rs").read_text())
    (examples/"stock_proof.rs").write_text(source[source.index("fn proves_edit("):source.index("/// Check an entry-file edit")])
    tests=(tree/"session/src/edit_tests.rs").read_text()
    case=tests[tests.index("fn removing_a_computed_style_names_that_it_reads_no_single_argument()"):]
    source_text=case[case.index("    let src ="):case.index("    std::fs::write(")]
    capture="fn removal_program() -> &'static str {\n"+source_text+"    src\n}\n"
    (examples/"proofs.rs").write_text(Path("oracle/proofs.rs").read_text()+capture)

def publication(source,live):
    start=source.index("impl Edit {")
    place=source.index("    pub(crate) fn place(",start)
    compile=source.index("fn compile<T>(",place)
    end=source.index("/// Compile the candidate at the app's original entry",compile)
    plan=(Path("oracle/adapter/timing.rs").read_text()
          +source[compile:source.index("    let timing = exact_session_host",compile)]
          +"    let clock = edit_timer_start(1+u32::from(mapped),true);\n"
          +Path("oracle/adapter/overlay.rs").read_text()
          +"    let compiled = compiler(&edit.entry, texts);\n"
          +"    edit_timer_end(1+u32::from(mapped),clock,compiled.is_ok(),&edit.after);\n    compiled\n}\n")
    body=Path("oracle/adapter/compile_range.rs").read_text()+Path("oracle/adapter/place.rs").read_text()+plan
    body+=Path("oracle/adapter/dispatch.rs").read_text()
    end=source.index("/// The authored value addressed",end)
    if live:
        return source[:start]+body+source[end:]
    helper=Path("oracle/adapter/failure.rs").read_text().split("fn edit_failure(")[0]
    return helper+body


def prepare_publication(tree):
    examples=tree/"session/examples"
    source=(tree/"session/src/edit.rs").read_text()
    item=source[source.index("pub struct Edit {"):source.index("pub(crate) struct StyleTarget")]
    start=source.index("impl Edit {")
    methods=source[start:source.index("/// The authored value addressed",start)]
    (examples/"edit_item.rs").write_text(item)
    (examples/"stock_publication.rs").write_text(methods)
    (examples/"publication.rs").write_text(Path("oracle/publication.rs").read_text())
