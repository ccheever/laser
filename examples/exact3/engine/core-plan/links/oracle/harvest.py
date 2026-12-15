"""Extend only a test module in a scratch copy to observe private interfaces."""
import shutil
from pathlib import Path


def copy_tree(src, dest):
    shutil.copytree(src, dest, symlinks=True, ignore=shutil.ignore_patterns(".git","target","node_modules"))


def install(tree):
    src = tree / "engine/core-plan/src"
    columns = src / "columns.rs"
    text = columns.read_text()
    publish = text[text.index("fn publish("):text.index("fn parse_view_box(")]
    assert publish.count("exact_core::Turn<'_>") == 1
    (src / "observe.rs").write_text(publish.replace("fn publish(", "fn observe(").replace("exact_core::Turn<'_>", "Recorder"))
    shutil.copy("oracle/probes.rs",src)
    columns.write_text(text+'\n#[cfg(test)]\n#[path="probes.rs"]\nmod probes;\n')
    regions = (src / "regions.rs").read_text()
    body = regions.split("        |b| {",1)[1].split("\n        },\n    )",1)[0]
    (src/"binding.rs").write_text("""fn binding<const LISTS: bool, const ROWS: u32>(
        p: &Plan, unit: Option<&crate::StyleUnit>, columns: Option<&'static ColumnLink>,
        b: &BindingsRow) -> Result<Option<Field>, &'static str> {
        """ + body.replace("super::", "crate::") + "\n}\n")
