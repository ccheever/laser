"""Overlay only the paths implemented in K. Each edit names its exact old boundary."""
def apply(src):
    def region(module,start,end,replacement):
        file=src/(module+'.rs')
        code=file.read_text()
        i=code.index(start)
        j=code.index(end,i+len(start))
        file.write_text(code[:i]+replacement+code[j:])
    region('capsule','        self.tick.encode(&mut w);','        for frame in &self.frames','')
    region('capsule','        let mut h = Hasher::new();','\n    }','''        grbindings::ffi::gr_chain(previous,self.tick.0,w.as_bytes(),
            self.hash.is_some(),self.hash.unwrap_or_default(),
            self.emitted.is_some(),self.emitted.unwrap_or_default()).unwrap()''')
    region('events','    match e.kind {','\n}', '''    let kind = match e.kind {
        InputKind::Arguments(_) => 4,
        InputKind::Message(_) => 5,
        _ => 0,
    };
    grbindings::ffi::gr_category(kind,e.player.0).unwrap() as u16''')
