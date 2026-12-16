"""Keep typed witnesses and actual native hooks beside the K registration."""
import re


def install(src, stock, replace, body):
    page = src/'page.rs'
    text = page.read_text()
    text = replace(text, 'pub struct Kind {', '    slab: RefCell<Slab>,', '''pub struct Kind {
    pub(crate) registration: crate::k::GsRegistration,
    pub(crate) name: &'static str,
    codec: Option<Codec>,
    pub(crate) type_id: TypeId,
    layout: Layout,
    copy_page: Option<unsafe fn(&Kind, *mut u8, *mut u8)>,
    drop_row: unsafe fn(*mut u8),
''')
    text = text.replace('copy_page: unsafe fn(&Kind, *mut u8, *mut u8),',
                        'copy_page: Option<unsafe fn(&Kind, *mut u8, *mut u8)>,')
    text = text.replace(', copy_bytes)', ', None)').replace(', clone_rows::<C>)', ', Some(clone_rows::<C>))')
    text = replace(text, '        let [align, offset, allocated]', '            copy_page: row.copy_page,', '''
        let registration = crate::k::gs_register(id, size as u64, rows as u32,
            class as u32, row.copy_page.is_some() as u32, row.drops as u32,
            codec.is_some() as u32, &layout).unwrap();
        assert_ne!(registration.rows, 0, "invalid row registration");
        Kind {
            registration,
            name,
            codec,
            type_id: row.type_id,
            layout: Layout::from_size_align(registration.size as usize,
                registration.alignment as usize).expect("a page's layout"),
''')
    text = body(text, 'id', '        self.registration.id')
    text = body(text, 'class', '''        match self.registration.class {
            0 => Class::Saved,
            1 => Class::Derived,
            _ => unreachable!("unregistered class"),
        }''')
    text = text.replace('self.drops {', 'self.registration.drops != 0 {')
    text = body(text, 'drops', '        self.registration.drops != 0')
    text = text.replace('self.offset as u64', 'self.registration.offset')
    text = text.replace('self.size as u64', 'self.registration.stride').replace('self.rows as u32','self.registration.rows')
    text = text.replace('    pub fn id(&self)', '''    pub(crate) fn page_rows(&self) -> usize { self.registration.rows as usize }

    pub(crate) fn row_size(&self) -> usize { self.registration.stride as usize }

    pub fn id(&self)''')
    old = '(self.copy_page)(self, from.ptr, to.ptr);'
    assert text.count(old)==1
    text = text.replace(old, '''match crate::k::gs_transfer(&self.registration).unwrap() {
            1 => copy_bytes(self, from.ptr, to.ptr),
            2 => (self.copy_page.expect("registered clone"))(self, from.ptr, to.ptr),
            _ => unreachable!("invalid transfer"),
        }''')
    page.write_text(text)
    for p in src.rglob('*.rs'):
        t = p.read_text()
        new = re.sub(r'\b(kind(?:\(\))?|k)\.rows\b', r'\1.page_rows()', t)
        new = re.sub(r'\bkind\.size\b', 'kind.row_size()', new)
        if p.name == 'guard.rs':
            new = new.replace('kind.offset as u64', 'kind.registration.offset')
        if new != t:
            p.write_text(new)
