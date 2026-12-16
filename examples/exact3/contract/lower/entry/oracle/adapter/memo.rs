use exact_plan::TypesId;
pub(crate) struct Memo(cl_ffi::memo::host::Session);
impl Default for Memo {
    fn default() -> Self {
        let mut s = cl_ffi::memo::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        Self(s)
    }
}
impl Memo {
    pub fn read(&mut self, domain: u32, name: &str) -> (u32, u64) {
        let mut word = [0];
        let status = cl_ffi::cl_entry_memo(&mut self.0, domain, name.as_bytes(), false, 0, &mut word).unwrap();
        (status, word[0])
    }
    pub fn put(&mut self, domain: u32, name: &str, value: u64) {
        assert_eq!(cl_ffi::cl_entry_memo(&mut self.0, domain, name.as_bytes(), true, value, &mut [0]).unwrap(), 4);
    }
    pub fn ty(&mut self, name: &str) -> Option<TypesId> {
        match self.read(2, name) {
            (1, id) => Some(TypesId(id as u32)),
            (0, _) => None,
            _ => panic!("type index"),
        }
    }
    pub fn remember_type(&mut self, name: &str, id: TypesId) {
        self.put(2, name, id.0 as u64);
    }
}
impl Memo {
    pub fn derive(&mut self, name: &str) -> Option<exact_plan::DerivesId> {
        match self.read(2, name) {
            (1, id) => Some(exact_plan::DerivesId(id as u32)),
            (0, _) => None,
            _ => panic!("static data index"),
        }
    }
    pub fn contains(&mut self, name: &str) -> bool {
        match self.read(2, name).0 {
            0 => false,
            1 => true,
            _ => panic!("target set"),
        }
    }
}
impl FromIterator<String> for Memo {
    fn from_iter<I: IntoIterator<Item=String>>(iter: I) -> Self {
        let mut set = Self::default();
        for name in iter { set.put(2, &name, 0); }
        set
    }
}
