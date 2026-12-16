        let mut input=vec![];
        super::bridge::field(&mut input,module);
        provider_bytes(&mut input,folder.as_os_str().as_encoded_bytes());
        super::bridge::field(&mut input,target.as_str());
        super::bridge::field(&mut input,&bindings);
        input.extend_from_slice(sources);
        let row=provider_job(1,id.as_bytes(),&input);
        let mut fields=row.as_slice();
        super::bridge::take(&mut fields);
        super::bridge::take(&mut fields);
        result.graph.select(next_path(&mut fields))?;
        #[cfg(test)]
        result.providers.push(BindingProbe{bindings:next_text(&mut fields).to_owned()});
        result.provider_rows.extend(row);
