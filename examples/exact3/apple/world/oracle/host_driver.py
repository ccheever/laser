"""Install the host continuation drivers in the disposable tree."""
from pathlib import Path

def apply_host(s,body,change,region):
    s=region(s,'        if let Some(host_layer) = host {','        Self {',"""        let mut host=host;
        let mut op=0;
        loop {
            op=crate::k::aw_executor(op,host.is_some(),cfg!(exact_world_snapshot)).unwrap();
            match op {
                0=>break,
                1=>executor=executor.with_host(host.take().unwrap(),capabilities),
                #[cfg(exact_world_snapshot)]
                2=>executor=executor.with_snapshot_sink(status.snapshot_sink.clone()),
                _=>unreachable!(),
            }
        }
""")
    s=body(s,'attach',Path('oracle/adapter/attach.inc').read_text())
    s=body(s,'detach','        Ok(self.aw_close(d,false).unwrap())')
    s=body(s,'close_lost','        self.aw_close(device,true);')
    s=body(s,'report_terminal_fault','''        let mut op=0;
        let mut sink=None;
        let mut value=false;
        loop {
            op=crate::k::aw_fault(op,value).unwrap();
            match op {
                0=>return,
                1=>value=self.terminal_fault_reported.swap(true,Ordering::SeqCst),
                2=>{sink=lock(&self.fault_sink).clone();value=sink.is_some();}
                3=>sink.as_ref().unwrap()(why),
                _=>unreachable!(),
            }
        }''')
    s=change(s,'        generation: u32,\n        replies:', '        device: crate::k::AwNull,\n        replies:')
    s=change(s,'                generation,\n                replies:', '                device: crate::k::aw_null(generation).unwrap(),\n                replies:')
    s=body(s,'generation','            self.device.generation')
    s=body(s,'submit','''            let mut tags=[0;2];
            let n=crate::k::aw_enqueue(&mut self.device,frame.picture().is_some(),&mut tags).unwrap();
            for &tag in &tags[..n as usize] {
                let body=match tag {
                    1=>ReplyBody::Committed,
                    2=>ReplyBody::Presentation(Presentation::NotReported),
                    _=>unreachable!(),
                };
                self.replies.push(Reply{submission,generation:self.device.generation,body});
            }''')
    s=body(s,'poll','''            let n=crate::k::aw_poll(&mut self.device).unwrap();
            assert_eq!(n,self.replies.len() as u64);
            std::mem::take(&mut self.replies)''')
    s=change(s,'        minimum: u64,\n        asking: bool,','        pace: crate::k::AwPace,')
    s=change(s,'                    minimum: 0,\n                    asking: false,','                    pace: Default::default(),')
    s=body(s,'updates','''            assert!(crate::k::aw_pacing(&mut self.pace,false,0,enabled).unwrap());
            Ok(())''')
    s=body(s,'rate','''            assert!(crate::k::aw_pacing(&mut self.pace,true,hz.get(),false).unwrap());
            Ok(())''')
    s=body(s,'register','            Err(aw_host_error(false))')
    return change(s,'/// Frame-thread host running',Path('oracle/adapter/host.inc').read_text()+'\n/// Frame-thread host running')
