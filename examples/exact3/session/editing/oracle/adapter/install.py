"""Install the staging driver and the range and component projections in scratch."""
from pathlib import Path


def writer(text):
    return text[:text.index("pub(crate) struct Staged")].replace("path::{Path, PathBuf}", "path::Path")+Path("oracle/adapter/writer.rs").read_text()


def install(tree):
    path=tree/"session/src/edit_stage.rs"
    path.write_text(writer(path.read_text()))
    path=tree/"session/src/edit.rs"
    edited=ranges(path.read_text())
    path.write_text(edited[:edited.index("fn header_end(")]+Path("oracle/adapter/header.rs").read_text()+edited[edited.index("fn element_attrs("):])
    path=tree/"session/src/edit_component.rs"
    src=path.read_text()
    path.write_text(src[:src.index("fn single_value(")]+Path("oracle/adapter/calls.rs").read_text()+src[src.index("#[cfg(test)]"):])


def private(tree):
    text=(tree/"session/src/edit.rs").read_text()
    start=text.index("fn offset(")
    splice=text[text.index("    let after = format!(\"{}{replacement}"):].splitlines()[0]
    return (text[start:text.index("fn element_attrs(",start)]
            +"fn splice(text:&str,cut:Range<usize>,replacement:&str)->String{\n"+splice+"\n    after\n}\n")


def prepare(tree):
    prepare_calls(tree)
    examples=tree/"session/examples"
    (examples/"edit_private.rs").write_text(private(tree))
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
    (examples/"stock_calls.rs").write_text(source[source.index("fn single_value("):source.index("#[cfg(test)]")])
