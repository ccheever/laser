// Input rows preserve the owner's order. K selects the visible sets and
// writes the complete SavedAdmission, including the digest of the plan.
fn admission_packet(sources: &Sources, role: &str, entry: Option<&Plan>, declarations: Option<&str>) -> Vec<u8> {
    use crate::preflight::transport::Wire;
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.string(role);
        w.string(&portable_path(&sources.admission_importer));
        w.string(&portable_path(&sources.admission_root));
        w.frame(6, |w| for name in &sources.linked_locals { w.string(name); });
        w.frame(6, |w| for row in &sources.package_admission {
            w.frame(8, |w| {
                w.string(&row.name);
                w.string(&row.digest);
                w.frame(6, |w| for name in &row.operations { w.string(name); });
                w.frame(6, |w| for (interface, name) in &row.events {
                    w.frame(6, |w| { w.string(interface); w.string(name); });
                });
                w.frame(6, |w| for step in &row.path {
                    w.frame(8, |w| {
                        w.string(&step.specifier);
                        w.flag(step.view);
                        w.flag(step.from_app);
                        w.string(&step.within);
                    });
                });
                w.frame(7, |w| for (name, digest) in &row.implementations {
                    w.frame(8, |w| { w.string(name); w.string(digest); });
                });
                match &row.web_provider {
                    Some(p) => w.frame(8, |w| { w.string(&p.name); w.string(&p.digest); }),
                    None => w.option(None),
                }
                w.option(row.owner.as_deref());
            });
        });
        w.option(declarations);
        match entry {
            None => w.option(None),
            Some(plan) => w.frame(8, |w| {
                w.frame(6, |w| for call in compiled_calls(plan) {
                    w.frame(8, |w| {
                        w.string(call.package);
                        w.string(call.operation);
                        w.option(call.owner.as_deref());
                        w.option(call.schema);
                    });
                });
                w.frame(6, |w| for event in compiled_events(plan) {
                    w.frame(6, |w| { w.string(event.package); w.string(event.name); });
                });
                w.frame(6, |w| for view in &plan.views {
                    w.frame(8, |w| { w.string(plan.str(view.package)); w.string(plan.str(view.tag)); });
                });
                w.flag(uses_clipboard_writer(plan));
            }),
        }
    });
    buffer.0
}

fn call_packet(declaration: &Value, call: &CompiledCall<'_>) -> Vec<u8> {
    let mut buffer = crate::preflight::transport::Wire(Vec::new());
    buffer.frame(8, |w| {
        w.value(declaration);
        w.string(call.operation);
        w.flag(call.send);
        w.flag(call.schema.is_some());
    });
    buffer.0
}

fn event_packet(declaration: &Value, event: &CompiledEvent<'_>) -> Vec<u8> {
    let mut buffer = crate::preflight::transport::Wire(Vec::new());
    buffer.frame(8, |w| {
        w.value(declaration);
        w.string(event.name);
        w.string(event.raised);
        w.frame(2, |w| w.0.extend(u64::from(event.hold).to_le_bytes()));
        w.frame(2, |w| w.0.extend(u64::from(event.budget).to_le_bytes()));
    });
    buffer.0
}
