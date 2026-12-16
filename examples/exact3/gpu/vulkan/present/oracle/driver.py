"""Add native call capture points to the disposable in-memory driver."""
def observe(path):
    source = path.read_text()
    def change(old,new):
        nonlocal source
        assert source.count(old)==1, old
        source=source.replace(old,new)
    change("pub struct Context {","""pub struct Context {
    pub effects: RefCell<Vec<(u64,u64)>>,
    pub fenced: Cell<bool>,""")
    change("timing: Cell::new(false),","timing: Cell::new(false), effects: Default::default(), fenced: Cell::new(true),")
    change("pub fn present_fences(&self) -> bool {\n        true","pub fn present_fences(&self) -> bool { self.fenced.get()")
    change("pub struct Configuration(Size);","pub struct Configuration(Size,pub bool);")
    change("Ok(Configuration(size))","Ok(Configuration(size,false))")
    change("Configuration(SIZE)", "Configuration(SIZE,false)")
    change("pub fn color_attachable(&self) -> bool {\n        false","pub fn color_attachable(&self) -> bool { self.1")
    change("Ok(Owned {\n            raw: self.handle(),\n            cx: self.clone(),\n        })\n    }\n    pub fn present_fences", """self.effects.borrow_mut().push((2,0));
        Ok(Owned {raw:self.handle(),cx:self.clone()})
    }
    pub fn present_fences""")
    # The number of issued binary requests distinguishes slot and image parts.
    change("self.call(Point::Binary)?;", """let mut effects=self.effects.borrow_mut();
        let n=effects.iter().filter(|e| e.0==3).count();
        effects.push((if n<3 {3} else {5},0));
        drop(effects);
        self.call(Point::Binary)?;""")
    change("self.call(Point::Fence)?;", """let mut effects=self.effects.borrow_mut();
        let slot=effects.last().is_some_and(|e|e.0==5);
        effects.push((if slot {6} else {4},0));
        drop(effects);
        self.call(Point::Fence)?;""")
    change("self.call(Point::ResetWsi)?;","self.effects.borrow_mut().push((10,fence.as_raw()));self.call(Point::ResetWsi)?;")
    change("assert!(timeout <= present::BOUND", "self.effects.borrow_mut().push((8,fence.as_raw()));assert!(timeout <= present::BOUND")
    change("let id = self.id.as_raw();", """let id = self.id.as_raw();
        self.cx.effects.borrow_mut().push((if rule==present::Release::Evidence {7}else{11},id));""")
    change("pub fn finish_front(&self, _: Instant) -> Result<(), R> {",
           "pub fn finish_front(&self, _: Instant) -> Result<(), R> { self.cx.effects.borrow_mut().push((9,self.id.as_raw()));")
    path.write_text(source)
