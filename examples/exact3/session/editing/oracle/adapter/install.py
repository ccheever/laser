"""Install the staging driver and the range and component projections in scratch."""
from pathlib import Path


def writer(text):
    return text[:text.index("pub(crate) struct Staged")].replace("path::{Path, PathBuf}", "path::Path")+Path("oracle/adapter/writer.rs").read_text()


def install(tree):
    path=tree/"session/src/edit_stage.rs"
    path.write_text(writer(path.read_text()))
    path=tree/"session/src/edit.rs"
    edited=ranges(path.read_text())
    target=Path("oracle/adapter/expression.rs").read_text()+Path("oracle/adapter/target.rs").read_text()
    edited=edited[:edited.index("impl Targets {")]+target+edited[edited.index("type SourceFiles"):]
    edited=(edited[:edited.index("/// Keep the compiler's repair.")]+Path("oracle/adapter/failure.rs").read_text()
            +edited[edited.index('#[path = "edit_stage.rs"]'):])
    path.write_text(edited[:edited.index("fn header_end(")]+Path("oracle/adapter/header.rs").read_text()+edited[edited.index("fn element_attrs("):])
    path=tree/"session/src/edit_component.rs"
    src=path.read_text()
    src=(src[:src.index("    fn nodes_at<")]+Path("oracle/adapter/nodes.rs").read_text()
         +src[src.index("    pub(super) fn excludes_id("):src.index("    fn value_instruction(")]
         +Path("oracle/adapter/code.rs").read_text()+src[src.index("    fn id_excludes("):])
    src=src[:src.index("    fn id_excludes(")]+src[src.index("    pub(super) fn literal("):]
    projection="".join(Path("oracle/adapter",name+".rs").read_text() for name in ("plan","domains_input","domains","calls"))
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
    original+="impl Compiled<'_> {\n"+source[source.index("    fn nodes_at<"):source.index("    pub(super) fn excludes_id(")]
    original+=source[source.index("    fn value_instruction("):source.index("    pub(super) fn literal(")]+"}\n"
    original+=source[source.index("/// The compiler identifies which state"):source.index("fn single_value(")]
    tests=(tree/"session/src/edit_tests.rs").read_text()
    start=tests.index("    let base =",tests.index("fn seeded_computed_test_ids_refuse_only_possible_collisions("))
    body=tests[start:tests.index("    let mut failures =",start)]
    (examples/"slot_sources.rs").write_text("fn slot_sources() -> [(&'static str, String,Option<i32>);9] {\n"+body+"    cases\n}\n")
    (examples/"domain_inputs.rs").write_text(Path("oracle/adapter/domains_input.rs").read_text())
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
