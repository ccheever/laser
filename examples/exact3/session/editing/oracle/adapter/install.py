"""Install the staging driver and the range and component projections in scratch."""
from pathlib import Path


def writer(text):
    return text[:text.index("pub(crate) struct Staged")].replace("path::{Path, PathBuf}", "path::Path")+Path("oracle/adapter/writer.rs").read_text()


def install(tree):
    path=tree/"session/src/edit_stage.rs"
    path.write_text(writer(path.read_text()))
    path=tree/"session/src/edit.rs"
    edited=publication(ranges(path.read_text()),True)
    target=Path("oracle/adapter/expression.rs").read_text()+Path("oracle/adapter/target.rs").read_text()
    edited=edited[:edited.index("impl Targets {")]+target+edited[edited.index("type SourceFiles"):]
    edited=(edited[:edited.index("/// Keep the compiler's repair.")]+Path("oracle/adapter/failure.rs").read_text()
            +edited[edited.index('#[path = "edit_stage.rs"]'):])
    edited=edited[:edited.index("fn proves_edit(")]+remove(edited)+Path("oracle/adapter/proof.rs").read_text()+edited[edited.index("/// Check an entry-file edit"):]
    path.write_text(edited[:edited.index("fn header_end(")]+Path("oracle/adapter/header.rs").read_text()+edited[edited.index("fn element_attrs("):])
    path=tree/"session/src/edit_component.rs"
    src=path.read_text()
    src=src[:src.index("    pub(super) fn component_targets(")]+src[src.index("    pub(super) fn argument_edit("):]
    src=(src[:src.index("    fn nodes_at<")]+Path("oracle/adapter/nodes.rs").read_text()
         +Path("oracle/adapter/code.rs").read_text()+"}\n"+src[src.index("/// The compiler identifies which state"):])
    projection="".join(Path("oracle/adapter",name+".rs").read_text() for name in ("plan","domains_input","domains","calls","views","exclusion","theme","style","literal_input","literal","candidate_input","component_targets"))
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
    helpers=parent[parent.index("fn nodes("):parent.index("struct Target {")]
    helpers+=parent[parent.index("type SourceFiles"):parent.index("fn apply_to(")]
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
    (examples/"literal_input.rs").write_text(Path("oracle/adapter/literal_input.rs").read_text())
    (examples/"derives.rs").write_text(Path("oracle/adapter/plan.rs").read_text().split("fn edit_nodes")[0])

    (examples/"style.rs").write_text(Path("oracle/style.rs").read_text())
    (examples/"theme.rs").write_text(Path("oracle/adapter/theme.rs").read_text())
    (examples/"views.rs").write_text(Path("oracle/adapter/views.rs").read_text())
    (examples/"domains.rs").write_text(Path("oracle/domains.rs").read_text())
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
    elements+=source[source.index("fn element_attrs("):source.index("fn proves_edit(")]
    (examples/"elements.rs").write_text(elements+remove(source))
    (examples/"stock_proof.rs").write_text(source[source.index("fn proves_edit("):source.index("/// Check an entry-file edit")])
    (examples/"proofs.rs").write_text(Path("oracle/proofs.rs").read_text())

def publication(source,live):
    start=source.index("impl Edit {")
    other=source.index("    pub(crate) fn compile_range(",start)
    place=source.index("    pub(crate) fn place(",other)
    compile=source.index("fn compile<T>(",place)
    end=source.index("/// Compile the candidate at the app's original entry",compile)
    plan=(source[compile:source.index("    let mut texts = edit.overlays.clone()",compile)]
          +Path("oracle/adapter/overlay.rs").read_text()
          +source[source.index("    let compiled = compiler(&edit.entry, texts);",compile):end])
    body=Path("oracle/adapter/place.rs").read_text()+plan
    if live:
        return source[:start]+"impl Edit {\n"+source[other:place]+"}\n"+body+source[end:]
    helper=Path("oracle/adapter/failure.rs").read_text().split("fn edit_failure(")[0]
    return helper+body


def prepare_publication(tree):
    examples=tree/"session/examples"
    source=(tree/"session/src/edit.rs").read_text()
    item=source[source.index("pub struct Edit {"):source.index("pub(crate) struct StyleTarget")]
    start=source.index("impl Edit {")
    relative=source[start:source.index("    pub(crate) fn compile_range(",start)]
    methods=source[source.index("    pub(crate) fn place(",start):source.index("/// Compile the candidate at the app's original entry",start)]
    (examples/"edit_item.rs").write_text(item)
    (examples/"stock_publication.rs").write_text(relative+methods)
    (examples/"publication.rs").write_text(Path("oracle/publication.rs").read_text())
