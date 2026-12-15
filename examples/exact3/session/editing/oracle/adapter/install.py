"""Keep public result types and replace only the writer in the scratch tree."""
from pathlib import Path


def writer(text):
    return text[:text.index("pub(crate) struct Staged")]+Path("oracle/adapter/writer.rs").read_text()


def install(tree):
    path=tree/"session/src/edit_stage.rs"
    path.write_text(writer(path.read_text()))
    path=tree/"session/src/edit.rs"
    path.write_text(ranges(path.read_text()))


def private(tree):
    text=(tree/"session/src/edit.rs").read_text()
    start=text.index("fn offset(")
    splice=text[text.index("    let after = format!(\"{}{replacement}"):].splitlines()[0]
    return (text[start:text.index("fn header_end(",start)]
            +"fn splice(text:&str,cut:Range<usize>,replacement:&str)->String{\n"+splice+"\n    after\n}\n")


def prepare(tree):
    examples=tree/"session/examples"
    (examples/"edit_private.rs").write_text(private(tree))
    (examples/"ranges.rs").write_text(Path("oracle/ranges.rs").read_text())


def ranges(text):
    start=text.index("fn offset(")
    splice=text[text.index("    let after = format!(\"{}{replacement}"):].splitlines()[0]
    replacement="use ses_bindings as k;\n"+Path("oracle/adapter/lines.rs").read_text()
    return (text[:start]+replacement+text[text.index("fn header_end(",start):]).replace(
        splice,"    let after = splice(text, cut.clone(), &replacement);",1)
