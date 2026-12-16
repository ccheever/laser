"""Install K source selection and ordered read sets in the disposable crate."""
from pathlib import Path
import shutil


def install_image(state, directory, replace, *, session_abi=False):
    shutil.copyfile(Path(__file__).with_name("image_bridge.rs"), directory / "image_bridge.rs")
    src = state.read_text()
    first = src.index("struct Image<'a, const DATA")
    head, body = src[:first], src[first:]
    for old, new in [
        ("    changes: &'a BTreeMap<usize, Value>,", "    changes: port::Changes<'a>,"),
        ("    reads: BTreeSet<usize>,", "    reads: port::ReadSet,"),
        ("            changes,\n            reads: BTreeSet::new(),", """            changes: port::Changes::borrow(changes),
            reads: port::ReadSet::default(),"""),
        ("        Some(&mut self.reads)", "        Some(self.reads.loan())"),
    ]:
        assert body.count(old) == 1, old
        body = body.replace(old, new)
    for name, request in [
        ("mutation", "u32::from(failed), index, None"),
        ("resource_failure", "3, index, None"),
        ("mutation_failure", "2, index, None"),
        ("resource", "4 + part as u32, i as usize, Some(part)"),
    ]:
        method = "    fn " + name + "("
        assert body.count(method) == 1, method
        start = body.index(" -> Result<Value, Trap> {", body.index(method)) + len(" -> Result<Value, Trap> {")
        end = body.index("\n    }", start)
        body = body[:start] + "\n        self.data_read(" + request + ", pc)" + body[end:]
    driver = Path(__file__).with_name("data_read.rs").read_text()
    if not session_abi:
        driver = driver.replace("use port::native::ffi as k;", "use crate::clock_abi as k;")
    body += "\n" + driver
    take = "core::mem::take(&mut image.reads)"
    assert head.count(take) == 1
    state.write_text(head.replace(take, take + ".finish()") + body)
    replace(state, "        let graph = &self.state.graph;\n        let index = id.0 as usize;", "\n    }", """        let index = id.0 as usize;
        let stored = self.state.graph.slots.get(index);
        let local = stored.is_some_and(|s| s.cell.is_none());
        let owner = if local { self.context.owner_slot(id.0).map(|(_, v)| v) } else { None };
        let staged = self.changes.value(index);
        let direct = if self.state.pending_direct_slots.is_empty() { None } else {
            self.state.session_port.as_ref().unwrap().direct(id, &self.state.pending_direct_slots)
        };
        match self.reads.slot(index, local, owner.is_some(), stored.is_some(), staged.is_some(), direct.is_some()) {
            1 => Ok(owner.unwrap().clone()),
            2 => Ok(stored.unwrap().value.clone()),
            3 => Ok(direct.unwrap().clone()),
            4 => Ok(staged.unwrap().clone()),
            8 => Err(Trap::Malformed { pc }),
            19 => Err(Trap::BadScope { pc, depth: 0 }),
            code => panic!("read status {code}"),
        }""")
    if session_abi:
        replace(state, "        self.journal\n            .push(format!(\"router ", "\n    }", """
            let mut bytes = Vec::new();
            loop {
                let width = port::native::ffi::cp_session_refusal_text(
                    intent.as_bytes(), message.as_bytes(), &mut bytes,
                ).unwrap() as usize;
                if width == bytes.len() { break; }
                bytes.resize(width, 0);
            }
            self.journal.push(String::from_utf8(bytes).unwrap());""")
        replace(state, "        self.params\n            .get(index as usize)", "\n    }", """
            match port::native::ffi::cp_session_param_loan(index.into(), self.params.len() as u64).unwrap() {
                0 => Err(Trap::BadParam { pc, index }),
                loan => Ok(self.params[loan as usize - 1].clone()),
            }""")
    for filename, field, count in [
        ("mount.rs", "image.reads", 3),
        ("settlement.rs", "scope.reads", 3),
        ("data.rs", "scope.reads", 1),
    ]:
        path = directory / filename
        source = path.read_text()
        assert source.count(field) == count, (filename, source.count(field))
        path.write_text(source.replace(field, field + ".finish()"))
