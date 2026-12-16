#[derive(Default)]
pub struct TextScan {
    offset: usize,
    words: [u64;9],
    hold: Option<TextSourceId>,
}

impl TextScan {
    fn poll(&mut self, text:&str, node:NodeKey, version:Option<TextVersion>,
            id:Option<&TextSourceId>, rule:WhiteSpace) -> Option<bool> {
        self.poll_page(text,node,version,id,rule,None)
    }
    fn poll_page(&mut self, text:&str, node:NodeKey, version:Option<TextVersion>,
            id:Option<&TextSourceId>, rule:WhiteSpace, pages:Option<[u64;8]>)->Option<bool>{
        let source=id.map_or(0, |s| alloc::rc::Rc::as_ptr(&s.0).addr() as u64);
        let size=tree_k::la_tree_scan_open(&mut self.words, text.len() as u64, source,
            node.index,node.generation,text.as_ptr().addr() as u64,version.map_or(0,|v| v.0),
            rule as u32,version.is_some()).unwrap();
        assert_ne!(size,0);
        let at=self.words[0] as usize;
        let bytes=&text.as_bytes()[at..at+(size-1) as usize];
        let result=match pages.filter(|_|!text.is_empty()) {
            Some(w)=>tree_k::la_tree_page_scan(&w,bytes,node.index,node.generation,rule as u32,&mut self.words).unwrap(),
            None=>tree_k::la_tree_scan_apply(&mut self.words,bytes).unwrap(),
        };
        self.offset=self.words[0] as usize;
        self.hold=if result==2 {id.cloned()} else {None};
        match result {0=>Some(false),1=>Some(true),2=>None,_=>unreachable!()}
    }
    pub fn step(&mut self,tree:&dyn LayoutTree,node:NodeKey)->Option<bool>{
        let (text,version,id)=tree.text_source(node);
        let rule=if text.is_empty(){WhiteSpace::Normal}else{tree.text_style(node).white_space};
        self.poll_page(text,node,version,Some(id),rule,tree.page_words(node))
    }
    #[cfg(test)]
    fn part(&mut self,text:&str,rule:WhiteSpace)->Option<bool>{
        self.poll(text,NodeKey::default(),None,None,rule)
    }
}
