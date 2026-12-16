    // The caller supplies the game's own compiled list, including its
    // originating package and module. This entry is only for Ordinary.
    pub fn describe_ordinary<G: Game>(
        name: &str,
        list: &'static crate::List,
        field: &'static str,
    ) -> Result<(Description, Vec<u8>), String>
    where G::Args: data::Named,
    {
        let mut reg = crate::Registration::new();
        let mut installed = [0; 8];
        for (row, item) in installed.chunks_exact_mut(4).zip([reg.lists()[0], list]) {
            row.copy_from_slice(&[
                item.id.0,
                item.columns.len() as u64,
                item.looks.len() as u64,
                item.resources.len() as u64,
            ]);
        }
        let mut settings = [0; 4];
        let mut wire = vec![0; 32];
        let n = crate::content_k::gc_content_registered(
            name.as_bytes(), &installed, &mut settings, &mut wire,
        ).unwrap();
        if n == 0 {
            return Err("Ordinary registration did not match the compiled lists".into());
        }
        wire.truncate(n as usize);
        let mut reader = data::Reader::new(&wire);
        let mut shape = Shape::decode(&mut reader).map_err(|e| e.to_string())?;
        reader.finish().map_err(|e| e.to_string())?;
        // Shape::decode reads a save header. Only the original derive
        // knows the public spellings for tool metadata.
        let Shape::Record(record) = &mut shape else { return Err("Missing Args record".into()) };
        record.name = <G::Args as data::Named>::NAME;
        let [member] = record.fields.as_mut_slice() else { return Err("Missing Args field".into()) };
        member.name = field;
        let compiled = [reg.lists()[0], list];
        reg.lists.clear();
        for id in &settings[2..] {
            let item = compiled.iter().find(|item| item.id.0 == *id)
                .ok_or("Unknown compiled list in Ordinary registration")?;
            reg = reg.list(item);
        }
        reg = reg.hz(settings[0] as u32).page_rows(settings[1] as usize);
        let mut d = build::<G, ()>(true, reg, Some(shape), None)?;
        G::finalize_description(&mut d);
        crate::development! { d.check_command_extents()?; }
        Ok((d, wire))
    }

    // Only the explicitly bound compiled list uses these body keys.
    // Unknown lists keep their registered constructors, even for equal IDs.
    pub fn describe_resources<G: Game>(
        list: &'static crate::List,
        bodies: &[u32],
    ) -> Result<Description, String> {
        let mut d = build::<G, ()>(true, G::registration(), None, Some((list, bodies)))?;
        G::finalize_description(&mut d);
        crate::development! { d.check_command_extents()?; }
        Ok(d)
    }

    fn resource_node(d: &mut Description, id: u64, body: u32) -> Result<u32, String> {
        let mut header = [0; 19];
        let mut names = [0; 32];
        let mut info = [0; 8];
        let n = crate::content_k::gc_content_resource_info(
            body, id, &mut header, &mut names, &mut info
        ).unwrap();
        if n == 0 { return Err("Resource declaration does not match the compiled game".into()) }
        let [a,b,c,form,tag,kind,unit,defaulted] = info;
        let name = |i: u32, j: u32| std::str::from_utf8(&names[i as usize..j as usize]).unwrap().to_owned();
        let leaf = d.push(Node::Leaf(header[n as usize - 1]));
        let node = match kind {
            0 => leaf,
            3 => d.push(Node::Seq { item: leaf, cap: None }),
            _ => return Err("Unknown resource member type".into()),
        };
        let member = Member {
            tag, name: name(b,c), node, defaulted: defaulted != 0,
            default: Vec::new(), unit: name(c,c+unit),
        };
        let form = [Form::Named, Form::Positional][form as usize];
        Ok(d.push(Node::Record(id, vec![name(a,b),name(0,a)], form, vec![member])))
    }
