fn pack_rows(rows: BTreeMap<u32, Vec<Track>>) -> Vec<u32> {
    let mut words = vec![rows.len().try_into().unwrap()];
    for (key, tracks) in &rows {
        words.extend([*key, tracks.len().try_into().unwrap()]);
    }
    for tracks in rows.into_values() {
        words.extend(encode(&tracks));
    }
    words
}

impl super::CoreLayoutDriver {
    fn bind_columns(mut self, plan: Vec<u32>) -> Self {
        self.columns = Some(Box::new(move |id, rem| {
            let size = cl_abi::cl_columns_query(&plan, id, rem.to_bits(), &mut []).unwrap();
            if size == 0 {
                return None;
            }
            assert!(size >= 3);
            let mut words = vec![0; size as usize];
            assert_eq!(cl_abi::cl_columns_query(&plan, id, rem.to_bits(), &mut words), Ok(size));
            Some(decode_tracks(words))
        }));
        self
    }

    pub fn with_columns(self, rows: BTreeMap<u32, Vec<Track>>) -> Self {
        let mut plan = pack_rows(rows);
        assert_eq!(cl_abi::cl_columns_install(true, &mut plan), Ok(0));
        self.bind_columns(plan)
    }
}

pub fn install(
    driver: Box<dyn LayoutDriver>,
    rows: BTreeMap<u32, Vec<Track>>,
) -> Result<Box<dyn LayoutDriver>, String> {
    let driver = (driver as Box<dyn core::any::Any>).downcast::<super::CoreLayoutDriver>();
    let mut plan = pack_rows(rows);
    match cl_abi::cl_columns_install(driver.is_ok(), &mut plan).unwrap() {
        0 => Ok(Box::new(driver.ok().unwrap().bind_columns(plan))),
        4 => Err(String::from("grid templates require the core layout driver")),
        _ => unreachable!(),
    }
}
