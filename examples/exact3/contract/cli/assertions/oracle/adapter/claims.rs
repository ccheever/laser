            let code = store.submit(2, owner, &item.pattern, kind, raw, &variants);
            let id = match code {
                0 => {
                    slugs.push(raw.to_owned());
                    continue;
                }
                1..=5 | 19 => "route-pages-invalid-segment",
                7..=13 => "route-pages-param-type",
                14 | 15 | 17 => "route-pages-collision",
                16 => "route-pages-duplicate",
                _ => panic!("page ABI {code}"),
            };
            let other = if matches!(code,14|17) {
                routes.rows[store.words[3] as usize].name.as_str()
            } else { "" };
            let parameter = match param_kind {
                Some(RouteParamKindAst::Enum(s)) => s.as_str(),
                _ => "",
            };
            let mut out = vec![0;128];
            let message = loop {
                let n = cli_k::cli_page_error(code,idx.try_into().unwrap(),item.route_name.as_bytes(),
                    raw.as_bytes(),store.url().as_bytes(),other.as_bytes(),parameter.as_bytes(),
                    &variants,&mut out).unwrap();
                if n == -1 {
                    out.resize(out.len().checked_mul(2).unwrap(),0);
                    continue;
                }
                out.truncate(usize::try_from(n).unwrap());
                break String::from_utf8(out).unwrap();
            };
            errors.push(pages_err(id,message,item.span));
