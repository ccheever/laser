from pathlib import Path
here=Path(__file__).parent

def adapt(text,part):
    text=text.replace('Arc<Mutex<Option<Result<P, String>>>>','Arc<Mutex<([u32;1],Option<Result<P, String>>)>>')
    text=text.replace('let slot = Arc::new(Mutex::new(None));','let slot = Arc::new(Mutex::new(([0],None)));')
    text=text.replace('*lock(&landed) = Some(prepared);','''{
                    let mut state=lock(&landed);
                    assert!(crate::k::ao_slot(&mut state.0,true).unwrap());
                    state.1=Some(prepared);
                }''')
    text=text.replace('*lock(&slot) = Some(Err','''let mut state=lock(&slot);
            assert!(crate::k::ao_slot(&mut state.0,true).unwrap());
            state.1=Some(Err''')
    text=text.replace('lock(&self.0).take()','''let mut state=lock(&self.0);
        if crate::k::ao_slot(&mut state.0,false).unwrap(){state.1.take()}else{None}''')
    text=part(text,'    fn waits(', '\n}\n\nimpl<B: LeasedBackend> TypedBackend',(here/'lease.rs').read_text())
    text=part(text,'        let deadline = match self.waits()', '    fn try_flight(','''        self.acquire(true)
    }
    fn try_lease(&self) -> Result<impl CredentialLease + '_, SecretError> {
        self.acquire(false)
    }
''')
    text=part(text,'#[derive(Clone, Copy, PartialEq, Eq)]\nenum Mode','struct Held','')
    text=text.replace('mode: Mode,','mode: u32,').replace('mode: Mode::Record,','mode: crate::k::ao_scope(false,true).unwrap(),')
    text=part(text,'        if let Some(answers) = lock(self.answers).as_mut()', '    fn inner(&self)', '''        let mut answers=lock(self.answers);
        match crate::k::ao_wrote(answers.is_some(),done.is_ok(),matches!(done,Ok(true))).unwrap(){
            1=>{answers.as_mut().unwrap().reads.insert(name.into(),Ok(value.map(Into::into)));},
            2=>{answers.as_mut().unwrap().reads.remove(name);},
            _=>{},
        }
    }
''')
    text=part(text,'        if self.mode == Mode::Serve', '    fn write_credential(', '''        let action={
            let answers=lock(self.answers);
            let cached=answers.as_ref().and_then(|a|a.reads.get(name));
            let action=crate::k::ao_read(self.mode,cached.is_some(),self.inner.is_some()).unwrap();
            match action {
                1=>return cached.unwrap().clone(),
                3=>return Err(SecretError::Busy),
                _=>action,
            }
        };
        let read=self.inner()?.read_credential(name);
        if action==2 {
            if let Some(a)=lock(self.answers).as_mut(){a.reads.insert(name.into(),read.clone());}
        }
        read
    }
''')
    return text
