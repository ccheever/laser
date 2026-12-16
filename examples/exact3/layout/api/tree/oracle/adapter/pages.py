def install(src, folder, method):
    p=src/"style/admission.rs"
    s=p.read_text().replace("pub(super) struct StoredText {",
        "pub(super) struct StoredText {\n    pub(super) pages:PageLease,")
    s=method(s,"new",body="Self::store(bytes,version,0)",start=s.index("impl StoredText"))
    s=s[:s.index("    /// Classify the text once")]+ "}\n"+(folder/"pages.rs").read_text()+s[s.index("/// Uses exported through"):]
    p.write_text(s)
    p=src/"style.rs"
    s=p.read_text().replace("StoredText::new(bytes, source.next_version())",
        "StoredText::store(bytes,source.next_version(),alloc::rc::Rc::as_ptr(&source.0).addr() as u64)")
    s=s.replace("    fn text_source(&self, node: NodeKey)", """    fn page_words(&self,_:NodeKey)->Option<[u64;8]>{None}
    fn text_source(&self, node: NodeKey)""")
    p.write_text(s)
    p=src/"style/tree.rs"
    p.write_text(p.read_text().replace("impl LayoutTree for SimpleTree {","""impl LayoutTree for SimpleTree {
    fn page_words(&self,k:NodeKey)->Option<[u64;8]>{
        self.k_read(k).n.text.as_ref().map(|t|{
            let mut w=t.pages.words();
            w[2]=t.version.0;
            w
        })
    }"""))
