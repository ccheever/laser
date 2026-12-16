"""Attach the shared memo to the disposable World slot. Sealed content stays with World."""
def install(stock,src):
    path=stock/'resources.rs'
    s=path.read_text()
    def change(old,new):
        nonlocal s
        assert s.count(old)==1,old
        s=s.replace(old,new)
    change("    paged_hash: Option<crate::paged::PagedHash>,","""    paged_hash: Option<crate::paged::PagedHash>,
    memo: Cell<crate::pages_abi::GcPageHash>,""")
    change("impl Slot {","""impl Slot {
    fn invalidate(&self) {
        self.hash.set(None);
        if self.paged_hash.is_some() {
            let mut state=self.memo.get();
            let _=crate::pages_abi::gc_pagehash_clear(&mut state).unwrap();
            self.memo.set(state);
        }
    }
""")
    change("        self.hash.set(None);\n        held","        self.invalidate();\n        held")
    change("self.slot.hash.set(None);","self.slot.invalidate();")
    change("                name: entry.name,", """                memo: Cell::new(schema.registration.paged.iter()
                    .find(|(id,..)| *id==entry.id)
                    .map(|(_,op,..)|op.initial).unwrap_or_default()),
                name: entry.name,""")
    change("        if let Some(hash) = cell.get().filter", """        if let Some(op) = self.slots[slot].paged_hash.filter(|op| !content && op.initial.kind!=0) {
            let entry=&self.slots[slot];
            let r=op.call(&entry.memo,entry.value.borrow().as_deref(),cached);
            store.work().add(Count::BytesHashed,r.charged);
            return r.digest;
        }
        if let Some(hash) = cell.get().filter""")
    change("let digest = hash(&**value, cached);","let digest = (hash.fallback)(&**value, cached);")
    (src/'resources.rs').write_text(s)
