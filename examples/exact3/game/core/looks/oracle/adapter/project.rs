impl Rows {
    fn diagnostic(name: &str, published: &data::Shape, detail: String, decode: bool) -> String {
        let ty = format!("{published:?}");
        let mut text = vec![0; name.len() + ty.len() + detail.len() + 128];
        let n = gc::gc_looks_diagnostic(
            &mut text,
            name.as_bytes(),
            ty.as_bytes(),
            detail.as_bytes(),
            decode,
        )
        .unwrap();
        text.truncate(n as usize);
        String::from_utf8(text).unwrap()
    }
    fn range(&self, log: bool, since: u64) -> &[PublicationChange] {
        let mut range = [0; 2];
        assert!(self
            .session
            .borrow_mut()
            .range(0, log, since, &mut range)
            .unwrap());
        &self.table[range[0] as usize..range[1] as usize]
    }
    fn find(&self, name: &str) -> Option<&Publish> {
        self.names.get(name)?;
        let key = self.registration.get(name)?;
        let at = self
            .session
            .borrow_mut()
            .find(0, key.try_into().unwrap())
            .unwrap();
        self.table.get(at as usize)?.value()
    }

    pub(crate) fn publish(&mut self, looks: &crate::Looks, serial: u64) {
        let session = self.session.get_mut();
        let mut names = self.names.clone();
        let mut registration = self.registration.candidate(&self.strings);
        let mut strings = self.strings.clone();
        loop {
            let mut slot = [0];
            let (id, value) = match session.next(0, &mut slot).unwrap() {
                1 => {
                    let any = looks.projected_value(slot[0] as usize);
                    let mut value = any.downcast_ref::<Published>().unwrap().0.clone();
                    value.declaration =
                        registration.bind(value.name(), &value.input, value.decoder);
                    let id = registration.rows[value.declaration as usize].name as usize;
                    if id == strings.len() {
                        strings.push(value.name());
                    }
                    (id, Some(value))
                }
                2 => (slot[0] as usize, None),
                3 => break,
                _ => unreachable!(),
            };
            let name = strings[id];
            let stated = value.is_some();
            let req = gc::gc_looks_directory_project(stated, false, 0, 0, serial, 0).unwrap();
            let prior = match req.action {
                5 => names.get(name),
                6 => names.remove(name),
                _ => unreachable!(),
            };
            let mut moved = [0];
            let ordinal = id.try_into().unwrap();
            match session.change(0, ordinal, stated, &mut moved).unwrap() {
                0 => assert!(prior.is_none()),
                1 => names.insert(name, id),
                2 | 3 => assert_eq!(prior, Some(id)),
                4 => names.insert(strings[moved[0] as usize], moved[0] as usize),
                _ => unreachable!(),
            }
            let key = self.table.len() + self.additions.len();
            if let Some(value) = value {
                self.additions.push(PublicationChange::stated(value));
            }
            assert!(session.apply(0, slot[0], ordinal, key as u64).unwrap());
        }

        // Old handles stay valid through the final transfer, including
        // changes for live values superseded or withdrawn this turn.
        let mut table = Vec::new();
        loop {
            let mut row = [0; 3];
            let change = match session.bind(0, table.len() as u64, &mut row).unwrap() {
                1 => {
                    let key = row[0] as usize;
                    let src = self
                        .table
                        .get(key)
                        .unwrap_or_else(|| &self.additions[key - self.table.len()]);
                    let mut value = src.value().unwrap().clone();
                    value.born = row[1];
                    PublicationChange::stated(value)
                }
                2 => PublicationChange::withdrawn(strings[row[2] as usize]),
                3 => break,
                _ => unreachable!(),
            };
            table.push(change);
        }
        registration.freeze();
        assert!(session.seal(0).unwrap());
        self.names = names;
        self.registration = registration;
        self.strings = strings;
        self.table = table;
        self.additions.clear();
    }
}
