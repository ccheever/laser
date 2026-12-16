    use crate::targets_binding::{write, Fields};
    let dependencies = crate::package_views::read(&app.join("package.json")).unwrap_or_default();
    let path = app.join("package.json").display().to_string();
    let mut history = Vec::new();
    let mut selected = None;
    loop {
        let input = provider_packet(interface,manifest,&dependencies,&path,&history);
        let data = write(&input,cli_k::cli_targets_provider);
        let mut fields = Fields(&data);
        match fields.word() {
            0 => return None,
            1 => history.push(Value::Bool(resolve::member_declares(app,&fields.read()))),
            2 => {
                let found = installed(&fields.read());
                history.push(found.as_ref().map_or(Value::Null, |v| Value::String(v.identity.name.clone())));
                if found.is_some() {
                    selected = found;
                }
            }
            3 => {
                let provider = selected.unwrap();
                assert_eq!(provider.identity.name, fields.read());
                return Some(Ok(provider));
            }
            4 => {
                let row = &interface.endorsed[fields.word()];
                return Some(Ok(WebProvider {
                    identity: ProviderIdentity { name: fields.read(), digest: row.digest.clone() },
                    file: row.file.clone(),
                    declaration: row.json.clone(),
                }));
            }
            5 => return Some(Err(fields.read())),
            _ => unreachable!(),
        }
    }
