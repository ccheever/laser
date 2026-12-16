"""Vectors for the layout group: private script vectors from a probe appended
to a scratch copy of the unmodified sources. The copy reports each change to
the box tree where it starts; nothing else in the copy changes."""
dependencies = ["fonts/schema", "geometry/kind"]
native_cases = []
required = ["core_layout_insert", "core_layout_attach", "core_layout_place", "core_layout_detach",
            "core_layout_orphan", "core_layout_remove", "core_layout_unchain", "core_layout_chain",
            "core_layout_walk", "core_layout_settle", "core_layout_paragraph",
            "core_layout_container", "core_layout_switch", "core_layout_constrain", "core_layout_restore",
            "core_layout_read", "core_layout_get"]
# core_layout_runs (a paragraph's runs once text nests in text) is K's at
# run time too, but no test of exact-core or a dependent nests text, so
# only the probe's scripts and the edge tests reach it.
focus_keys = {"tree": ["scripts", "scripts_b", "scripts_c", "tree_edges"]}


def patch(path, old, new, count=1):
    from pathlib import Path
    text = Path(path).read_text()
    assert text.count(old) == count, old
    Path(path).write_text(text.replace(old, new))


def prepare(rust, group, generated, run):
    import shutil
    from pathlib import Path
    base = rust / "engine/core"
    shutil.copytree(base / "src", "probe")
    shutil.copyfile(group / "oracle/probe.rs", "probe/layout_seam/k_probe.rs")
    with Path("probe/layout_seam.rs").open("a") as f:
        f.write("\npub(crate) mod k_probe;\n")
    seam = "probe/layout_seam.rs"
    patch(seam, "        self.rows.insert(id, row)?;\n",
          "        self.rows.insert(id, row)?;\n        k_probe::mount(self, id);\n")
    patch(seam, "        let row = self.row(id)?;\n        if row.parent != Some(parent) || before == Some(id) {",
          "        k_probe::place(id, parent, before);\n        let row = self.row(id)?;\n"
          "        if row.parent != Some(parent) || before == Some(id) {")
    patch(seam, "            d.place_before(id, parent, next)?;\n",
          "            k_probe::placed(next);\n            d.place_before(id, parent, next)?;\n")
    patch(seam, "        self.depends(id, named, false, j)?;\n        if let Some(p) = parent {",
          "        self.depends(id, named, false, j)?;\n        k_probe::unmount(id);\n        if let Some(p) = parent {", 2)
    patch(seam, "        let Some(cur) = rows.get(delta.id) else {\n            return Ok(());\n        };\n",
          "        let Some(cur) = rows.get(delta.id) else {\n            return Ok(());\n        };\n"
          "        k_probe::settle(&delta, cur.interior == delta.interior);\n")
    patch("probe/layout_seam/inheritance.rs",
          "        let Some(parent) = self.row(id)?.parent else {\n            return Ok(());\n        };\n",
          "        let Some(parent) = self.row(id)?.parent else {\n            return Ok(());\n        };\n"
          "        super::k_probe::subscribe(self, id, parent, old, new);\n")
    patch("probe/layout_seam/session.rs", "            if (row.kind == off",
          "            super::k_probe::switch(id, off, on, enable);\n            if (row.kind == off")
    patch("probe/layout_seam/session.rs", "            let space = space.validate()?;\n            let row = s.layout.row(id)?;",
          "            let space = space.validate()?;\n            super::k_probe::constrain(id, space);\n"
          "            let row = s.layout.row(id)?;")
    # Visibility only: the probe reads the heads and the paragraph root.
    patch("probe/layout_seam/inheritance.rs", "struct Subscribers(Vec", "struct Subscribers(pub(super) Vec")
    patch("probe/layout_seam/inheritance.rs", "    fn head(&self", "    pub(super) fn head(&self")
    patch("probe/layout_seam/runs.rs", "    fn paragraph_root(", "    pub(super) fn paragraph_root(")
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main() { layout_seam::k_probe::collect(); }\n")
    run("env", "OUT_DIR=" + str(generated), "rustc", "--edition", "2021", "-O", "-Cpanic=abort",
        "-Cdebug-assertions=yes", "-Awarnings", "probe/lib.rs", "-o", "probe-layout")
    run("./probe-layout")
