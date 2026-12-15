"""Keep public result types and replace only the writer in the scratch tree."""
from pathlib import Path


def writer(text):
    return text[:text.index("pub(crate) struct Staged")]+Path("oracle/adapter/writer.rs").read_text()


def install(tree):
    path=tree/"session/src/edit_stage.rs"
    path.write_text(writer(path.read_text()))
