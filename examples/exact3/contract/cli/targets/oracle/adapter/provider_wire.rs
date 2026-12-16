fn provider_packet(interface: &SelectedDeclaration, manifest: &crate::Manifest, dependencies: &Value,
    path: &str, history: &[Value]) -> Vec<u8> {
    use crate::preflight::transport::Wire;
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.string(&interface.name);
        w.string(path);
        w.value(&manifest.json["implementations"]);
        w.value(&dependencies["dependencies"]);
        w.frame(6, |w| for row in &interface.endorsed {
            w.frame(8, |w| {
                w.string(&row.subpath);
                w.value(&row.json);
            });
        });
        w.frame(6, |w| history.iter().for_each(|item| w.value(item)));
    });
    buffer.0
}

fn covers_packet(name: &str, json: &Value) -> Vec<u8> {
    use crate::preflight::transport::Wire;
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.string(name);
        w.value(json);
    });
    buffer.0
}
