        let identity=k::ce_settle(self.view.scene.session(),self.view.generation,shown.session,
            shown.generation,self.session.is_some()).unwrap();
        if identity!=0 {return Verdict::ALL[identity as usize]}
        let session=self.session.as_mut().unwrap();
        let receipt=session.settle_receipt(&mut self.view.status,shown.revision,present).is_ok();
        if present {
            let verdict=k::ce_acknowledge(receipt,receipt && self.view.scene.acknowledge(&shown).is_ok()).unwrap();
            if verdict!=0 {return Verdict::ALL[verdict as usize]}
        } else {
            #[cfg(exact_native)]
            let facts=(self.view.sites.submit,self.receiver.captured,self.view.sites.native_views);
            #[cfg(not(exact_native))]
            let facts=(false,false,false);
            #[cfg(not(exact_core_no_std))]
            let matches=self.window.in_flight_host_commands.as_ref().is_some_and(|(ack,_)| *ack==shown);
            #[cfg(exact_core_no_std)]
            let matches=false;
            let effects=k::ce_refuse(receipt,cfg!(exact_native),cfg!(not(exact_core_no_std)),facts.0,
                facts.1,facts.2,SELECT & exact_core_plan::HOST_COMMANDS != 0,matches).unwrap();
            if effects==0 {return Verdict::OutOfOrder}
            if effects&1!=0 {self.view.scene.refused();}
            #[cfg(exact_native)]
            if effects&2!=0 {self.receiver.refused.push(shown.revision);}
            #[cfg(all(exact_native,not(exact_core_no_std)))]
            if effects&4!=0 {self.clear_dialog_flight(shown);}
            #[cfg(not(exact_core_no_std))]
            if effects&8!=0 {self.window.in_flight_host_commands=None;}
        }
