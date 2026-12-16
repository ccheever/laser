            let mut check=vec![];
            super::bridge::field(&mut check,name);
            let mut tuple=&s[5..];
            let product=super::bridge::take(&mut tuple);
            provider_bytes(&mut check,product);
            let action=package_job(1+u8::from(row.live),&check)?;
            if action.is_empty(){continue;}
            if action!=b"." {
                let message=std::str::from_utf8(&action).map_err(|e|e.to_string())?;
                return Err(if message.starts_with(" has "){format!("{id}.{name}{message}")}else{format!("{id}{message}")});
            }
