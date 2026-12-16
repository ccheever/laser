        let packet = transport::interface(declaration);
        let data = crate::targets_binding::write(&packet, cli_k::cli_requirements_interface);
        let mut fields = crate::targets_binding::Fields(&data);
        while !fields.0.is_empty() {
            let name = fields.read();
            let alternatives = (0..fields.word()).map(|_| fields.read()).collect();
            requirements.operations.push(Operation {
                name,
                grants: Vec::new(),
                alternatives,
            });
        }
