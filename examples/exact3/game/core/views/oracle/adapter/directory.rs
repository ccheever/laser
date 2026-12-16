// LookRows belongs to the session. A clone that will be edited gets
// its own directory on first loan. The original stays available to any
// outstanding reader. The source rows also feed Frames' change recorder.
#[derive(Default)]
struct ViewsCache(std::cell::OnceCell<Directory>);
impl Clone for ViewsCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}
struct Directory {
    table: std::cell::RefCell<crate::directory::host::Session>,
    types: std::collections::HashMap<std::any::TypeId, u64>,
}
#[derive(Clone, Copy)]
pub(crate) struct ViewsLoan<'a> {
    rows: &'a LookRows,
    directory: &'a Directory,
}

impl LookRows {
    fn views_cache(&self) -> &ViewsCache {
        #[cfg(debug_assertions)]
        return &self.2;
        #[cfg(not(debug_assertions))]
        return &self.1;
    }

    pub(crate) fn views_loan(&self) -> ViewsLoan<'_> {
        let directory = self.views_cache().0.get_or_init(|| {
            let mut directory = crate::directory::host::Session::new(1).unwrap();
            directory.create(0).unwrap();
            let mut types = std::collections::HashMap::new();
            for (i, (row, _, value, _, spelling)) in self.0.iter().enumerate() {
                let fresh = types.len() as u64 + 1;
                let token = *types.entry(value.as_ref().type_id()).or_insert(fresh);
                let word = match value.downcast_ref::<crate::views_word::Style>() {
                    Some(style) => style.value,
                    None => u32::try_from(i).unwrap(),
                };
                assert_eq!(
                    directory.put(0, *row, token, spelling.as_bytes(), word).unwrap(),
                    1,
                    "invalid held row"
                );
            }
            Directory { table: directory.into(), types }
        });
        ViewsLoan { rows: self, directory }
    }
}

impl ViewsLoan<'_> {
    pub(crate) fn read<T: LookRow>(self, key: &str) -> T {
        use crate::views_word::Style;
        use std::any::TypeId;
        let ty = TypeId::of::<T>();
        let token = self.directory.types.get(&ty).copied().unwrap_or(0);
        let mut result = [0; 2];
        let status = {
            let mut directory = self.directory.table.borrow_mut();
            directory.read(
                0, fnv1a(T::NAME.as_bytes()), token, key.as_bytes(),
                T::KEYS.contains(&key), cfg!(debug_assertions), &mut result,
            ).unwrap()
        };
        #[cfg(debug_assertions)]
        {
            let (searches, decodes) = self.rows.1.get();
            self.rows.1.set((searches + result[1], decodes));
        }
        match status {
            1 => {
                let word = u32::try_from(result[0]).unwrap();
                if ty == TypeId::of::<Style>() {
                    (&Style { value: word } as &dyn Any).downcast_ref::<T>().unwrap().clone()
                } else {
                    self.rows.0[word as usize].2.downcast_ref::<T>().unwrap().clone()
                }
            }
            2 => no::missing(T::NAME, key.to_owned()),
            _ => panic!("invalid directory loan"),
        }
    }
}
