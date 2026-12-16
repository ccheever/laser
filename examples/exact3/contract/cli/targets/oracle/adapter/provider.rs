    use crate::targets_binding::{write, Fields};
    let dependencies = crate::package_views::read(&app.join("package.json")).unwrap_or_default();
    let path = app.join("package.json").display().to_string();
    let mut history = Vec::new();
    loop {
        let input = provider_packet(interface,manifest,&dependencies,&path,&history);
        let data = write(&input,cli_k::cli_targets_provider_lease);
        let mut fields = Fields(&data);
        match fields.word() {
            0 => return None,
            1 => history.push(ProviderReply::Member(resolve::member_declares(app,&fields.read()))),
            2 => history.push(ProviderReply::Installed(installed(&fields.read()))),
            3 => match history.swap_remove(fields.word()) {
                ProviderReply::Installed(Some(provider)) => return Some(Ok(provider)),
                _ => unreachable!(),
            },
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
