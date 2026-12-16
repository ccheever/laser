            Some(rendered(|dst| st_k::st_describe(ty.as_bytes(),key.as_bytes(),
                files[file].0.as_bytes(),fields.as_bytes(),dst).unwrap()))
