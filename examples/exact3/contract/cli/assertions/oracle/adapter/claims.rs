            let code = store.submit(2, owner, &item.pattern, kind, raw, &variants);
            let name = &item.route_name;
            let url = store.url();
            let other = || routes.rows[store.words[3] as usize].name.as_str();
            let (id, message) = match code {
                0 => {
                    slugs.push(raw.to_owned());
                    continue;
                }
                1..=5 | 7..=13 => (
                    if code <= 5 { "route-pages-invalid-segment" } else { "route-pages-param-type" },
                    format!("`pages=` on route `{name}` item {idx} ({raw:?}): {}", page_reason(code, param_kind, &variants))
                ),
                14 => ("route-pages-collision",format!("`pages=` on route `{name}` produces `{url}`, which collides with literal route `{}`",other())),
                15 => ("route-pages-collision",format!("`pages=` on route `{name}` produces `{url}`, which collides with a declared `redirect`")),
                16 => ("route-pages-duplicate",format!("`pages=` on route `{name}` contains duplicate or case-colliding segment {raw:?} (`{url}`)")),
                17 => ("route-pages-collision",format!("`pages=` on route `{name}` produces `{url}`, which collides with a page of route `{}`",other())),
                19 => ("route-pages-invalid-segment",format!("`pages=` on route `{name}` item {idx} ({raw:?}) is not a valid URL segment")),
                _ => panic!("page ABI {code}"),
            };
            errors.push(pages_err(id,message,item.span));
