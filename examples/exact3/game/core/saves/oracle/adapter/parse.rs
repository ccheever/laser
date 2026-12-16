    fn head(r: &mut Reader<'a>) -> Result<(u32, Identity), LoadError> {
        let src = r.rest();
        let h = crate::ks::gc_saves_identify(&src[..src.len().min(28)]).unwrap();
        match h.code {
            0 => { r.take(28)?; Ok((h.version, Identity {logic:h.logic, content:h.content})) },
            1 => Err(LoadError::NotASave),
            2 => Err(LoadError::Version {saved:h.version}),
            3 => Err(DecodeError::End {at:h.at as usize}.into()),
            _ => unreachable!(),
        }
    }

    fn read_sections_k<const SCAN: bool>(
        bytes:&'a [u8], work:&mut impl FnMut(), inspect:Option<bool>, schema:Option<&Schema>,
    )->Result<Parsed<'a>,LoadError> {
        use crate::ks as k;
        if !k::gc_saves_fits(u64::try_from(bytes.len()).unwrap()).unwrap() {
            let p = Self::read_wide::<SCAN>(bytes,work)?;
            if let Some(capsule)=inspect {
                // WIDE_INPUT_VALIDATION
            }
            return Ok(p);
        }
        let mut rows = Scratch::<u32,96>::new(96);
        let mut nodes = Scratch::<u64,512>::new(512);
        // Only v3 needs the expanded pending block. Retry the actual
        // block length on a short loan, never the length of the save.
        let mut scratch=Scratch::<u8,256>::new(256);
        let mut directory=Scratch::<k::GcParsedEntry,32>::new(32);
        let wanted=schema.map(|s|saved_ids(s.content.len(),
            s.content.iter().map(|&i|s.resources[i].id)));
        let wanted= wanted.as_deref().map_or(&[][..],|w|&w[..]);
        let mut found=Scratch::<u32,16>::new(wanted.len());
        let p = loop {
            let p=k::gc_saves_catalog(bytes,SCAN,inspect.is_some(),inspect.unwrap_or(false),
                crate::development::DELIVERY,cfg!(exact_game_two_contacts),&mut rows,&mut nodes,
                &mut scratch,&mut directory,wanted,&mut found).unwrap();
            match p.code {
                10 if p.why==9 => {
                    let at=p.input as usize;
                    let len=u32::from_le_bytes(bytes[at..at+4].try_into().unwrap());
                    let next=save_loan(len as usize+8)?;
                    assert!(next>scratch.len());
                    scratch=Scratch::new(next);
                }
                12 => rows=Scratch::new(save_grow(rows.len(),usize::try_from(p.detail).unwrap().saturating_mul(3))?),
                13 => nodes=Scratch::new(save_grow(nodes.len(),0)?),
                14 => directory=Scratch::new(save_grow(directory.len(),p.detail as usize)?),
                _ => break p,
            }
        };
        for _ in 0..p.order { work(); }
        let at = p.at as usize;
        let id = p.detail;
        match p.code {
            0 => (),
            1 => return Err(LoadError::NotASave),
            2 => return Err(LoadError::Version {saved:p.version}),
            3 => return Err(DecodeError::End {at}.into()),
            4 => {
                let what = match p.why {
                    2 => "a length within the bytes",
                    3 => "a count within the bytes",
                    4 => "UTF-8",
                    5 => "the end of the value",
                    6 => "a shape",
                    7 => "a shape nested at most 64 deep",
                    8 => "unique field tags; give each field its own tag",
                    9 => "a count whose entries fit in the remaining bytes",
                    10 => "resources in increasing id order; write each resource once in id order",
                    11 => "valid compact save section",
                    _ => unreachable!(),
                };
                return Err(DecodeError::Invalid {at, what}.into());
            }
            5 => return Err(LoadError::Chance {saved:id,current:CHANCE_ID}),
            6 => return Err(LoadError::UnknownStorage {id,storage:u8::try_from(p.why).unwrap()}),
            7 => return Err(LoadError::DuplicateResource {id}),
            8 => return Err(LoadError::ContentSection {id}),
            9 => return Err(LoadError::DuplicateCapability {
                name:std::str::from_utf8(&bytes[at..at+p.why as usize]).unwrap().into()
            }),
            10 => return Err(input_error(p.why,at,u32::try_from(id).unwrap())),
            _ => unreachable!(),
        }
        let blob = |at:u32| -> &'a [u8] {
            section_loan(&mut Reader::new(&bytes[at as usize..])).unwrap()
        };
        let mut entries = Vec::new();
        let mut values = Vec::new();
        let mut caps = Vec::new();
        // Frozen images and ContentOps still borrow the Rust Entry
        // projections. All boundaries and storage kinds come from K.
        let span=|start:u32,len:u32| &bytes[start as usize..][..len as usize];
        let count=(p.columns+p.resources) as usize;
        for row in &directory[..count] {
            let tag=row.storage as u8;
            let digest=(tag==CONTENT).then_some(row.digest);
            let shape=if tag==CONTENT {None} else {
                Some(Shape::decode(&mut Reader::new(span(row.header,row.width)))?)
            };
            entries.push(Entry {id:row.id, shape, digest, compact:tag==COMPACT});
            let raw=span(row.body,row.size);
            let mut dst=if tag==COMPACT {
                vec![0;k::gc_section_capacity(raw,true).unwrap() as usize]
            } else {Vec::new()};
            let block=k::gc_saves_materialize(row,raw,&mut dst).unwrap();
            values.push(match block.status {
                0=>{assert_eq!(dst.len(),block.length as usize); Cow::Owned(dst)},
                1=>Cow::Borrowed(&raw[..block.length as usize]),
                _=>unreachable!("verified save section"),
            });
        }
        for row in &directory[count..count+p.caps as usize] {
            caps.push((std::str::from_utf8(span(row.header,row.width)).unwrap(),span(row.body,row.size)));
        }
        let resources = if p.columns==0 {std::mem::take(&mut entries)} else {entries.split_off(p.columns as usize)};
        let resource_values = if p.columns==0 {std::mem::take(&mut values)} else {values.split_off(p.columns as usize)};
        Ok(Parsed {
            catalog:p, directory, content_slots:found, version:p.version, identity:Identity {logic:p.logic,content:p.content},
            hz:p.hz, args_shape:Shape::decode(&mut Reader::new(&bytes[40..p.shape_end as usize]))?,
            columns:entries, resources, tick:p.tick, seed:p.seed, args:blob(p.args),
            content_args:blob(p.content_args), allocator:blob(p.allocator), column_rows:values,
            resource_values, input:blob(p.input), messages:blob(p.messages), cues:blob(p.cues),
            digest:p.digest, capabilities:caps,
        })
    }
