    fn head(r: &mut Reader<'a>) -> Result<(u32, Identity), LoadError> {
        let src = r.rest();
        let h = crate::ks::gc_saves_head(&src[..src.len().min(28)]).unwrap();
        match h.code {
            0 => { r.take(28)?; Ok((h.version, Identity {logic:h.logic, content:h.content})) },
            1 => Err(LoadError::NotASave),
            2 => Err(LoadError::Version {saved:h.version}),
            3 => Err(DecodeError::End {at:h.at as usize}.into()),
            _ => unreachable!(),
        }
    }

    fn read_counted<const SCAN: bool>(
        bytes: &'a [u8], work: &mut impl FnMut(),
    ) -> Result<Parsed<'a>, LoadError> {
        Self::read_sections_k::<SCAN>(bytes,work,None)
    }

    fn read_sections_k<const SCAN: bool>(
        bytes:&'a [u8], work:&mut impl FnMut(), inspect:Option<bool>,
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
        let p = loop {
            let p = if let Some(capsule)=inspect {
                k::gc_saves_inspect(bytes,capsule,crate::development::DELIVERY,cfg!(exact_game_two_contacts),
                    &mut rows,&mut nodes,&mut scratch).unwrap()
            } else {
                k::gc_saves_parse(bytes, SCAN, &mut rows, &mut nodes).unwrap()
            };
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
            Reader::new(&bytes[at as usize..]).bytes().unwrap()
        };
        let mut entries = Vec::new();
        let mut values = Vec::new();
        let mut caps = Vec::new();
        let mut offsets = rows.chunks_exact(3);
        for triple in offsets.by_ref().take((p.columns+p.resources) as usize) {
            let r = &mut Reader::new(&bytes[triple[0] as usize..triple[1] as usize]);
            let (id, tag) = (r.u64()?,r.u8()?);
            let digest = (tag==CONTENT).then(|| r.u64().unwrap());
            let shape = (tag!=CONTENT).then(|| Shape::decode(r).unwrap());
            entries.push(Entry {id, shape, digest, compact:tag==COMPACT});
            let raw = blob(triple[2]);
            values.push(if tag==COMPACT {
                let mut dst = vec![0;k::gc_section_capacity(raw,true).unwrap() as usize];
                let block = k::gc_lz_decompress(raw,&mut dst).unwrap();
                assert_eq!(block.status,0);
                Cow::Owned(dst)
            } else { Cow::Borrowed(raw) });
        }
        for triple in offsets.take(p.caps as usize) {
            caps.push((std::str::from_utf8(blob(triple[0])).unwrap(),blob(triple[2])));
        }
        let resources = if p.columns==0 {std::mem::take(&mut entries)} else {entries.split_off(p.columns as usize)};
        let resource_values = if p.columns==0 {std::mem::take(&mut values)} else {values.split_off(p.columns as usize)};
        Ok(Parsed {
            version:p.version, identity:Identity {logic:p.logic,content:p.content},
            hz:p.hz, args_shape:Shape::decode(&mut Reader::new(&bytes[40..p.shape_end as usize]))?,
            columns:entries, resources, tick:p.tick, seed:p.seed, args:blob(p.args),
            content_args:blob(p.content_args), allocator:blob(p.allocator), column_rows:values,
            resource_values, input:blob(p.input), messages:blob(p.messages), cues:blob(p.cues),
            digest:p.digest, capabilities:caps,
        })
    }
