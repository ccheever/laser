"""Mount the K derive table. Two original white-box tests inspect the Rust view."""
from pathlib import Path
import shutil


def install_derives(state, directory, replace):
    def edit(path, old, new):
        body = path.read_text()
        assert body.count(old) == 1, (path, old)
        path.write_text(body.replace(old, new))

    mount = directory / "mount.rs"
    shutil.copyfile(Path(__file__).with_name("derive_bank.rs"), directory / "derive_bank.rs")
    edit(directory / "port.rs", 'include!("guard_bank.rs");',
         'include!("guard_bank.rs");\ninclude!("derive_bank.rs");')
    edit(state, "    derives: Vec<Option<Derived>>,",
         "    #[cfg(test)]\n    derives: Vec<Option<Derived>>,")
    edit(mount, "        derives: vec![None; p.derives.len()],",
         "        #[cfg(test)]\n        derives: vec![None; p.derives.len()],")
    edit(mount, "    let mut state = State {",
         "    session.port.start_derives(p.derives.len())?;\n    let mut state = State {")
    edit(mount, "let derived = if let Some(slot) = direct(", "let (slot, alias) = if let Some(slot) = direct(")
    replace(mount, "            Derived {\n                slot,\n                alias: Some(",
            "        } else {\n            let name = p.str(row.name);", "            (slot, Some(cell))\n")
    edit(mount, """            Derived { slot, alias: None }
        };
        state.derives[index] = Some(derived);""", """            (slot, None)
        };
        let port = state.session_port.as_ref().unwrap();
        port.install_derive(index, slot, p.slots.len(), SELECT & crate::PAGINATED != 0, alias)?;
        #[cfg(test)]
        { state.derives[index] = port.derived(index as u32); }""")
    replace(mount, "        for cell in state\n            .derives", "            turn.retain(cell,",
            """        for cell in state.session_port.as_ref().unwrap().alias_cells() {
""")
    for path in state, directory / "append.rs":
        edit(path, "state.derives.get(id.0 as usize)?.as_ref()?", "state.session_port.as_ref()?.derived(id.0)?")
    edit(state, "self.state.derives.get(i as usize).and_then(Option::as_ref)",
         "self.state.session_port.as_ref().and_then(|port| port.derived(i))")
