    let message=bridge::text(|dst|bridge::ffi::at_packages_select(packages.selected(),canvas,resident,dst));
    if message.is_empty(){Ok(packages)}else{Err(message)}
