            let mut paths = vec![0u32; 2];
            paths.extend(list.iter().map(|&i| u32::try_from(i).unwrap()));
            paths[0] = paths.len().try_into().unwrap();
            paths.extend(reader.field.iter().map(|&i| u32::try_from(i).unwrap()));
            paths[1] = paths.len().try_into().unwrap();
            paths.extend(reader.key.iter().map(|&i| u32::try_from(i).unwrap()));
            let draft = crate::shapes_bridge::project(&paths, &value.to_bytes());
            let mut reply = draft.as_slice();
            let mut rows = Vec::new();
            let contents = baked.content.entry(site).or_default();
            while let Some((&tag, tail)) = reply.split_first() {
                if tag == b'E' {
                    return Err(std::str::from_utf8(tail).unwrap().to_owned());
                }
                assert_eq!(tag, b'S');
                let (source, next) = projected_field(tail);
                let content = contents.load(source)?;
                let (&tag, tail) = next.split_first().unwrap();
                if tag == b'E' {
                    return Err(std::str::from_utf8(tail).unwrap().to_owned());
                }
                assert_eq!(tag, b'K');
                let (key, next) = projected_field(tail);
                rows.extend([key.to_owned(), content.data(site)]);
                reply = next;
            }
