def install(patch):
    def replace(start,end,body):
        patch("region_drafts.rs",start,end,body)

    replace("        files[filename]","            .get(document.activation",'''
        super::file_bytes(files,filename,&[],3).expect("document")
''')
    replace("    let paths = if literal_build", "    let view = view_for",'''
    let (store,rows)=super::string_pairs(&templates);
    let paths=super::write_k(|dst|regions_k::web_regions_paths(&store,&rows,literal_build as u32,dst)).unwrap();
''')
    replace("            serde_json::to_string(&hints)", "        )\n    } else",'''
            {
                let mut store=vec![];
                let mut rows=vec![];
                for path in hints {
                    rows.extend([u32::try_from(store.len()).unwrap(),path.len().try_into().unwrap()]);
                    store.extend_from_slice(path.as_bytes());
                }
                super::write_k(|dst|regions_k::web_regions_paths(&store,&rows,2,dst)).unwrap()
            }
''')
    replace("    let fallback = plan.routes.iter()", ";\n", "    let fallback = patterns.fallback.is_some()")
    replace("String::from_utf8(files[file].clone())", ".map_err", 'String::from_utf8(super::file_bytes(files,file,&[],3).expect("document"))')
    replace("            files.insert(shell.clone()", "            cold_documents.push", '''
            super::file_edit(files,&shell,original.as_bytes(),0);
''')
    replace("            files.insert(file.clone()", "        }\n    }\n    if !query_shells", '''
            super::file_edit(files,file,format!("{before}{after}").as_bytes(),0);
''')
    replace("    let mut query_shells", "    let prelude =", """
    let mut query_shells=Vec::new();
""")
    replace("            query_shells.insert", "        }\n        if let Some(mut code)", """
            query_shells.push((url.as_str(),shell,file.as_str()));
""")
    replace("        let mut rows: Vec<serde_json::Value>", "    }\n    if !cold_documents", """
        let src=super::file_bytes(files,"routes.json",&[],3).expect("routes");
        let query=plan.str(plan.query_params[0].name);
        let mut store=vec![];
        let mut spans=vec![];
        for (url,shell,file) in query_shells {
            for item in [url,shell.as_str(),file] {
                spans.extend([u32::try_from(store.len()).unwrap(),item.len().try_into().unwrap()]);
                store.extend_from_slice(item.as_bytes());
            }
        }
        let mut work=vec![];
        let result=super::write_k(|dst|{
            work.resize(137+spans.len()/3+dst.len(),0);
            regions_k::web_regions_query(&src,&store,query.as_bytes(),&spans,&mut work,
                &mut vec![0;dst.len()],&mut vec![0;dst.len()],dst)
        }).map_err(|e|serde_json::from_slice::<Vec<serde_json::Value>>(&src).err().map_or(e,|err|err.to_string()))?;
        #[cfg(test)] {manifest_rows+=work[136];}
        super::file_edit(files,"routes.json",result.as_bytes(),0);
""")
    replace("            let html = files.get_mut", "                import_map,", '''
            let mut html=super::file_bytes(files,&file,&[],3).ok_or("Missing cold document")?;
            cold.install(
                &mut html,
''')
    replace("            outcome.scripted.push", "(file);", '''
            super::file_edit(files,&file,&html,2);
            outcome.scripted.push''')
    replace("        files.append(&mut region_files)", ";\n", '        super::file_edit(files,"",&super::file_map::flat(&region_files),1)')
    replace("        let mut entries = BTreeMap::new();","        for (file, activation,", """
        let mut entries=vec![];
""")
    replace("            entries.insert(", "            let map = if let Some", """
            entries.push((file.clone(),route,template.as_str(),press.is_some()));
""")
    replace("        let urls: BTreeMap", "        super::file_edit(files,\"\",", """
        let mut store=vec![];
        let mut spans=vec![];
        let mut add=|value:Option<&str>|{
            if let Some(v)=value {
                spans.extend([u32::try_from(store.len()).unwrap(),v.len().try_into().unwrap()]);
                store.extend_from_slice(v.as_bytes());
            } else {
                spans.extend([u32::MAX,0]);
            }
        };
        add(Some(&kernel));
        add(press_module.as_deref());
        add(url_module.as_deref());
        for (name,path) in &templates {
            add(Some(name));
            add(Some(path));
        }
        for r in plan.routes.iter() {
            add(Some(plan.str(r.name)));
            add(Some(plan.str(r.pattern)));
        }
        let mut pressed=vec![];
        for (file,route,template,press) in entries {
            add(Some(&file));
            add(Some(route));
            add(Some(template));
            pressed.push(press as u8);
        }
        #[cfg(test)]
        let metrics=[u64::from(manifest_rows),census.publication_work.activation_bytes.get() as u64,
            census.publication_work.url_bytes.get() as u64,census.publication_work.url_writes.get() as u64,
            census.publication_work.max_single_write_bytes.get() as u64];
        #[cfg(not(test))]
        let metrics=[];
        let manifest=super::write_k(|dst|regions_k::web_regions_manifest(&store,&spans,
            templates.len().try_into().unwrap(),plan.routes.len().try_into().unwrap(),&pressed,
            &metrics,&mut vec![0;dst.len()],&mut vec![0;dst.len()],dst))?;
        census.regions=Some(serde_json::from_slice(manifest.as_bytes()).map_err(|e|e.to_string())?);
""")
