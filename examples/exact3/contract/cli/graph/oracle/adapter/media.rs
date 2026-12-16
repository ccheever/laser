        use cli_k::media::{CliGraphWord, CliGraphFace, CliGraphFamily};
        let mut bytes = Vec::new();
        let mut word = |s: &str| {
            let first = u32::try_from(bytes.len()).unwrap();
            bytes.extend_from_slice(s.as_bytes());
            CliGraphWord { first, last: bytes.len().try_into().unwrap() }
        };
        let mut families = Vec::new();
        let mut faces = Vec::new();
        let mut paths = Vec::new();
        for font in files.iter().flat_map(|file| &file.fonts) {
            families.push(CliGraphFamily { name: word(&font.name),
                first: faces.len().try_into().unwrap(), count: font.faces.len().try_into().unwrap() });
            for face in &font.faces {
                faces.push(CliGraphFace { source: word(&face.source),
                    weight: face.weight.map_or(0, |[lo,hi]| (u32::from(lo)<<16)|u32::from(hi)),
                    italic: face.italic.into() });
            }
        }
        for sound in files.iter().flat_map(|file| &file.sounds) {
            paths.push(word(&sound.source));
        }
        let mut keep = vec![0u8; families.len()+paths.len()];
        assert_eq!(cli_k::media::cli_graph_media(&bytes,&families,&faces,&paths,&mut keep).unwrap(),0);
        let mut selected = keep.into_iter();
        let fonts = files.iter_mut().flat_map(|file| std::mem::take(&mut file.fonts))
            .filter(|_| selected.next().unwrap()!=0).collect();
        let sounds = files.iter_mut().flat_map(|file| std::mem::take(&mut file.sounds))
            .filter(|_| selected.next().unwrap()!=0).collect();
