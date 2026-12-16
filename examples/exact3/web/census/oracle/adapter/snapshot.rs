            let answer = crate::expr::dataset::snapshot_words(plan, binding.expr, scope);
            let failed = answer.is_err();
            let detail = match answer {
                Ok(words) => words.iter().map(|word| format!("{word:?}")).collect::<Vec<_>>().join(", "),
                Err(why) => why,
            };
            let route = format!("{route:?}");
            let render = |fix| {
                let mut bytes = vec![0;detail.len()+route.len()+96];
                let n = k::web_census_snapshot(route.as_bytes(),detail.as_bytes(),failed,fix,&mut bytes).unwrap();
                census_text(&bytes,n)
            };
            let message = render(false);
            if !message.is_empty() {
                let d = finding(2,&message,&render(true),provenance::range(map,site,app).ok().as_ref());
                return Err(Box::new(d));
            }
