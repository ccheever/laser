"""Replace the compatibility view once layout and both line solvers are K."""
from pathlib import Path


def install(src):
    path = src / "distribution.rs"
    text = path.read_text()
    # Earlier groups keep the original layout caller. Only its unchanged
    # private distribution tests still need that caller's Target shape here.
    text = text.replace("use exact_layout_unit::FlexItem;", "#[cfg(test)]\nuse exact_layout_unit::FlexItem;")
    text = text.replace("#[derive(Clone, Copy, Debug)]", "#[cfg(test)]\n#[derive(Clone, Copy, Debug)]", 1)
    text = text.replace("impl Target {", "#[cfg(test)]\nimpl Target {", 1)
    tests = text[text.index("#[cfg(test)]\nmod tests"):]
    text = text[:text.index("    #[cfg(test)]\n    pub fn step")] + "}\n"
    path.write_text(text + Path(__file__).with_suffix(".rs").read_text() + "\n" + tests)

    path = src / "fast_path.rs"
    text = path.read_text().replace("use crate::distribution::Target;", "use flex_k::FxTarget as Target;")
    begin = text.index("        let t = &mut items[index as usize];")
    end = text.index("\n    }", begin)
    path.write_text(text[:begin] + """        let t = k::fx_targets_at(items, index).unwrap();
        let size = k::fx_stack_step(&mut self.0, t.base, t.grow, t.through).unwrap();
        k::fx_targets_finish(items, index, size).unwrap()""" + text[end:])

    # The three wire views are shared with the untouched stock observation.
    for path in (src/"layout.rs", src/"layout/cold.rs"):
        text = path.read_text()
        text = text.replace("use crate::distribution::{Resolution, Target};",
                            "use crate::distribution::{Resolution, Targets};")
        text = text.replace("Vec<Target>", "Targets")
        text = text.replace("self.targets[self.i].size.raw()", "self.targets.row(self.i).size")
        text = text.replace("self.targets[self.i].size", "U::from_raw(self.targets.row(self.i).size)")
        text = text.replace("self.targets[self.i].css.shrink.to_bits()", "self.targets.row(self.i).shrink")
        text = text.replace("self.targets.get(self.i).map_or(0, |t| t.size.raw() as u32)",
                            "self.targets.get(self.i).map_or(0, |t| t.size as u32)")
        assert "self.targets[self.i]." not in text
        path.write_text(text)
