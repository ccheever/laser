use exact_module_schema::{ModuleSchema, TypeRef};
pub fn put(bytes: &mut Vec<u8>, s: &str) {
    bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    bytes.extend(s.as_bytes())
}
fn ty(bytes: &mut Vec<u8>, t: &TypeRef) {
    let (tag, arg) = match t {
        TypeRef::Unit => ("Unit", String::new()),
        TypeRef::Bool => ("Bool", String::new()),
        TypeRef::String { .. } => ("String", String::new()),
        TypeRef::Bytes { .. } => ("Bytes", String::new()),
        TypeRef::Handle { .. } => ("Handle", String::new()),
        TypeRef::List { .. } => ("List", String::new()),
        TypeRef::Option { .. } => ("Option", String::new()),
        TypeRef::Int { min, .. } => ("Int", min.map(|n| n.to_string()).unwrap_or_default()),
        TypeRef::Float { min, .. } => (
            "Float",
            min.map(|n| serde_json::json!(n).to_string())
                .unwrap_or_default(),
        ),
        TypeRef::Named { name } => ("Named", name.clone()),
    };
    put(bytes, tag);
    put(bytes, &arg)
}
pub fn declarations(s: &ModuleSchema, root: &TypeRef) -> Vec<u8> {
    let mut v = vec![];
    ty(&mut v, root);
    for e in &s.enums {
        for val in e
            .members
            .iter()
            .map(String::as_str)
            .chain(std::iter::once(""))
        {
            for x in ["E", &e.name, val, "", ""] {
                put(&mut v, x)
            }
        }
    }
    for shape in &s.shapes {
        for x in ["S", &shape.name, "", "", ""] {
            put(&mut v, x)
        }
        for f in &shape.fields {
            for x in ["F", &shape.name, &f.name] {
                put(&mut v, x)
            }
            ty(&mut v, if f.optional { &TypeRef::Unit } else { &f.ty });
        }
    }
    v
}
pub fn event(ev: &exact_module_door::DoorTraceEvent) -> (u32, Vec<u8>) {
    use exact_module_door::DoorTraceEvent::*;
    let tag = match ev {
        CallAdmitted { .. } => 1,
        CallRefused { .. } => 2,
        CallCompleted { .. } => 3,
        CallCancelled { .. } => 4,
        CallbackInvoked { .. } => 5,
        CallbackDroppedStale { .. } => 6,
        Published { .. } => 7,
        ViewCommandRecorded { .. } => 8,
        ViewCommandDelivered { .. } => 9,
        ViewCommandDiscarded { .. } => 10,
        DurableIssued { .. } => 11,
        DurableSettled { .. } => 12,
        SessionDestroyed { .. } => 13,
        ActivationDeferredPrewarm { .. } => 14,
        ActivationStarted { .. } => 15,
        BusyStarted { .. } => 16,
        BusyEnded { .. } => 17,
    };
    let value = serde_json::to_value(ev).unwrap();
    let mut data = vec![];
    for (name, args) in value.as_object().unwrap() {
        put(&mut data, name);
        for (k, v) in args.as_object().unwrap() {
            put(&mut data, k);
            put(&mut data, &v.to_string());
        }
    }
    (tag, data)
}

// Each group consists of rows starting with '+' followed by a terminator.
// Iteration is the public type's BTree order. Keep numbers as decimal
// scalars and strings unquoted, including map keys and callback names.
pub fn snapshot(v: &super::DoorSnapshot) -> Vec<u8> {
    use exact_module_door::Binding;
    let mut b = Vec::new();
    put(&mut b, &v.package_id);
    put(&mut b, &v.provider);
    put(
        &mut b,
        match v.binding {
            Binding::Double => "1",
            Binding::Fixture => "2",
            Binding::Real => "3",
        },
    );
    put(&mut b, &v.session_state.to_string());
    put(&mut b, &v.durable_state.to_string());
    for id in &v.pending_requests {
        put(&mut b, "+");
        put(&mut b, &id.to_string());
    }
    put(&mut b, "");
    for (id, t) in &v.pending_wakes {
        put(&mut b, "+");
        put(&mut b, &id.to_string());
        put(&mut b, &t.to_string());
    }
    put(&mut b, "");
    for map in [&v.stream_positions, &v.pending_gaps] {
        for (name, count) in map {
            put(&mut b, "+");
            put(&mut b, name);
            put(&mut b, &count.to_string());
        }
        put(&mut b, "");
    }
    for (id, cb, t) in &v.active_callbacks {
        put(&mut b, "+");
        put(&mut b, &id.to_string());
        put(&mut b, cb);
        put(&mut b, &t.to_string());
    }
    put(&mut b, "");
    b
}
