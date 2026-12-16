            let node = selected.node;
            let mut buf = vec![0; 64];
            let (address, label) = loop {
                let n = k::ses_inspect_present(
                    node.node.unwrap_or_default(), node.node.is_some(), node.keys.is_some(),
                    node.test_id.is_some(), node.test_id.as_deref().unwrap_or_default().as_bytes(), &mut buf
                ).unwrap();
                if n == -1 {
                    inspect_grow(&mut buf);
                    continue;
                }
                if n < 0 {
                    return Err(internal(&inspect_string(|dst| k::ses_inspect_present_error(n, dst))));
                }
                buf.truncate(n as u32 as usize);
                let mut address = String::from_utf8(buf).unwrap();
                let label = address.split_off((n >> 32) as usize);
                break (address, label);
            };
            let expected = PresentedNode {
                node: node.node.unwrap(), site: node.site, keys: node.keys.unwrap(),
                presented: selected.presented_revision, source_revision: selected.source_revision,
            };
