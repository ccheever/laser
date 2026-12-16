            let node = selected.node;
            let mut buf = [0; 64];
            let slot=parts::reference(0).map_err(|e|internal(&e))?;
            let n = k::ses_inspect_present(
                node.node.unwrap_or_default(), node.node.is_some(), node.keys.is_some(),
                node.test_id.is_some(), &slot, &mut buf
            ).map_err(|e|internal(&format!("{e:?}")))?;
            if n < 0 {
                return Err(internal(&inspect_string(|dst| k::ses_inspect_present_error(n, dst))));
            }
            let split=(n>>32) as usize;
            let address=String::from_utf8(buf[..split].to_vec()).map_err(|e|internal(&e.to_string()))?;
            let mut label=Vec::new();
            let fields=vec![std::borrow::Cow::Borrowed(node.test_id.as_deref().unwrap_or_default().as_bytes())];
            parts::expand(&buf[split..n as u32 as usize],&fields,&mut label,parts::PAGE).map_err(|e|internal(&e))?;
            let label=String::from_utf8(label).map_err(|e|internal(&e.to_string()))?;
            let expected = PresentedNode {
                node: node.node.unwrap(), site: node.site, keys: node.keys.unwrap(),
                presented: selected.presented_revision, source_revision: selected.source_revision,
            };
