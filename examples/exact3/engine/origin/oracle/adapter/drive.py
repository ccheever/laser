from pathlib import Path

def install(body):
    body('lib','pub fn port_write(',Path('oracle/adapter/write.rs').read_text())
    for op,signature,call in [(1,'fn run(&mut self)', 'self.engine.run()'),
                              (2,'fn sync(&mut self, question:', 'self.engine.sync(input.take().unwrap())'),
                              (3,'fn resize(&mut self, viewport:', 'self.engine.resize(viewport)')]:
        setup='let mut input=Some(question);' if op==2 else ''
        accepted='matches!(result,Some(Verdict::Accepted))' if op==3 else 'true'
        resize='''
                5=>{
                    self.viewport=viewport;
                    if let Some(shared)=self.hook.as_ref() {
                        let mut hook=shared.borrow_mut();
                        let due=hook.state.set_viewport(viewport.height as f64);
                        hook.debt(1,0,due);
                    }
                }''' if op==3 else ''
        body('lib',signature,f'''        {setup}
        let mut result=None;
        let mut before=0;
        let mut phase=0;
        loop {{
            phase=k::eo_drive({op},phase,self.engine.posted_len()>0,false,{accepted}).unwrap();
            match phase {{
                1=>{{let _=self.run();}},
                3=>{{before=self.engine.next_turn_index(); result=Some({call});}},
                4=>self.after_turns(before),{resize}
                6=>self.publish_owed(),
                7=>return result.unwrap(),
                _=>unreachable!(),
            }}
        }}''')
    body('lib','fn deliver(&mut self, capability:', '''        let mut phase=0;
        let mut payload=Some(reply);
        let mut result=None;
        let mut before=0;
        let source=matches!(capability,Capability::Source(_));
        loop {
            phase=k::eo_drive(4,phase,false,source,result.is_none()).unwrap();
            match phase {
                2=>result=self.admit(capability).err(),
                3=>{
                    before=self.engine.next_turn_index();
                    let value=payload.take().unwrap();
                    result=Some(match capability {
                        Capability::Engine(cap)=>self.engine.deliver(cap,value),
                        Capability::Source(cap)=>self.deliver_served(cap,value),
                    });
                }
                4=>self.after_turns(before),
                6=>self.publish_owed(),
                7=>return result.unwrap(),
                8=>{
                    let Capability::Engine(cap)=capability else {unreachable!()};
                    result=Some(self.engine.deliver(cap,payload.take().unwrap()));
                }
                _=>unreachable!(),
            }
        }''')
