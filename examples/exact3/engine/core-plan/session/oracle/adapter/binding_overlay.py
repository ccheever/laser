"""Feed the same binding protocol at launch, design refresh and settlement."""
from pathlib import Path
import shutil


def install_bindings(directory, replace):
    def edit(path, old, new):
        body = path.read_text()
        assert body.count(old) == 1, (path, old)
        path.write_text(body.replace(old, new))

    for name in ("binding.rs", "binding_wire.rs"):
        shutil.copyfile(Path(__file__).with_name(name), directory / name)
    edit(directory / "port.rs", 'include!("derive_bank.rs");',
         'include!("derive_bank.rs");\ninclude!("binding.rs");')
    mount = directory / "mount.rs"
    replace(mount, "            let value = match evaluator(&body, p, &mut image) {",
            "            journal.append(&mut image.journal);", """            let (value, _) = port::initial(field, evaluator(&body, p, &mut image), false)
                .map_err(|e| format!("binding {}: {e:?}", index.0))?;
""")
    hooks = directory / "hooks.rs"
    replace(hooks, "                    let value = match eval(&body, p, &mut image) {",
            "                    dynamic.push((*slot, field, value));", """                    let (mut value, theme) = port::initial(field, eval(&body, p, &mut image), links.theme.is_some())
                        .map_err(|e| format!("binding {}: {e:?}", b_id.0))?;
                    if theme {
                        value = Some((links.theme.unwrap().themed)(p, field, value.unwrap()));
                    }
""")
    settle = directory / "settlement.rs"
    for path, mask, indent in [(mount, "links.property_mask", " "*24), (settle, "SELECT", " "*28)]:
        replace(path, indent + "if !(" + mask + " & crate::CONTROLS != 0",
                "\n" + indent[:-4] + "}\n", indent + "port::property(" + mask + ", err)?;")
    edit(settle, """                    if state.order_members {
                        scope.deriving = id.0;
                    }""", """                    let target = port::Target::project(&binding.target);
                    scope.deriving = target.scope(state.order_members, DATA) as u32;""")
    replace(settle, "                    let v =\n                        eval(state.run, &binding.body,",
            "                    journal.append(&mut scope.journal);", """                    let result = eval(state.run, &binding.body, &self.plan, &mut scope);
                    let (_, v) = target.outcome(result, false)
                        .map_err(|trap| refuse(ActionError::Trap(trap), CoreFault::InvalidPlan))?;
                    let v = v.unwrap();
""")
    edit(settle, """                if let (true, Destination::Resource(resource)) = (DATA, &binding.target) {
                    let resource = *resource;""", """                let target = port::Target::project(&binding.target);
                let request = target.scope(state.order_members, DATA);
                if request == 0x100000000 {
                    let Destination::Resource(resource) = binding.target else { unreachable!() };""")
    replace(settle, "                if state.order_members {\n                    if let Destination::Derive",
            "                        if let Err(err) = crate::field::publish::<SELECT>(", """                scope.deriving = request as u32;
                let outcome = eval(state.run, &binding.body, &self.plan, &mut scope);
                let (action, mut value) = target.outcome(outcome, state.theme.is_some())
                    .map_err(|trap| refuse(ActionError::Trap(trap), CoreFault::InvalidPlan))?;
                journal.append(&mut scope.journal);
                candidate.subscribe(&state.graph, index, scope.reads.finish());
                match (action, &binding.target) {
                    (1..=3, &Destination::Property(node, field, _)) => {
                        if action == 3 {
                            value = Some((state.theme.unwrap().themed)(&self.plan, field, value.unwrap()));
                        }
""")
    edit(settle, "                    Destination::Style(site, field, ref forms, view, id) => forms.publish(",
         "                    (4, &Destination::Style(site, field, ref forms, view, id)) => forms.publish(")
    edit(settle, "                    Destination::Derive(slot, ty, id) => {",
         "                    (5, &Destination::Derive(slot, ty, id)) => {")
    edit(settle, """                    }
                }
            }
            drop(agenda);""", """                    }
                    _ => unreachable!("binding target"),
                }
            }
            drop(agenda);""")
