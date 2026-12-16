"""Install the request controller only in the scratch browser provider."""
def transport(src):
    src=src.replace('pub struct Browser {','pub struct Browser {\n    session: [u64;6],')
    src=src.replace('        let mut child = Command::new("bun")','''        let mut session = [0;6];
        assert_eq!(step(&mut session,0,false,0),0);
        let spawn = Command::new("bun")''').replace('            .spawn()','''            .spawn();
        let op=step(&mut session,2,spawn.is_err(),0);
        let mut child = spawn''')
    src=src.replace('        let mut browser = Self {','''        let mut browser = Self {
            session,''')
    src=src.replace('        let startup = browser.line()?;', '''        assert_eq!(op,2);
        let startup=browser.line();
        let op=step(&mut browser.session,2,startup.is_err(),0);
        let startup=startup?;
        assert_eq!(op,9);''')
    start=src.index('        let input = self.input.as_mut().unwrap();')
    end=src.index('\n    }',start)
    src=src[:start]+'''        let op=step(&mut self.session,1,false,1);
        assert_eq!(op,1);
        let input=self.input.as_mut().unwrap();
        let written=writeln!(input,"{request}");
        let op=step(&mut self.session,2,written.is_err(),0);
        written.map_err(|e|format!("write browser request: {e}"))?;
        assert_eq!(op,2);
        let line=self.line();
        let op=step(&mut self.session,2,line.is_err(),1);
        let line=line?;
        assert_eq!(op,9);
        serde_json::from_str(&line).map_err(|e|format!("invalid browser response: {e}"))'''+src[end:]
    src=src.replace('''        drop(self.input.take());
        let _ = self.child.wait();''','''        let mut op=step(&mut self.session,3,false,0);
        if op<0 { op=self.session[2] as i32; }
        if op==3 {
            drop(self.input.take());
            op=step(&mut self.session,2,false,0);
        }
        // Unwinding a panicking host must also release the child.
        drop(self.input.take());
        let result=self.child.wait();
        if op==4 { let _=step(&mut self.session,2,result.is_err(),0); }''')
    return 'use crate::lc_computed::session as step;\n'+src
