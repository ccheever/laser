        let session=self.session.as_mut().expect("a booted session");
        session.taken(&mut self.view.status,next.map(|r| r.header.revision))
            .map_err(|e|format!("freeze published core epoch: {e:?}"))?;
        let plan=|resolved| k::ce_publish_freeze(true,cfg!(exact_native),cfg!(not(exact_core_no_std)),
            ROUTES,EDITS,next.is_some(),SELECT & exact_core_plan::HOST_COMMANDS!=0,resolved).unwrap();
        let effects=plan(false);
        #[cfg(not(exact_native))]
        {
            if effects&1!=0 {self.view.covered.forget();}
            if effects&2!=0 {session.release_records();}
        }
        #[cfg(not(exact_core_no_std))]
        {
            if effects&4!=0 {self.retire_image_sizes(next.unwrap());}
            if effects&8!=0 {
                self.resolve_host_commands();
                if plan(!self.window.resolved_host_commands.is_empty())&16!=0 {
                    let h=next.unwrap().header;
                    let ack=exact_scene::Acknowledgement::new(h.session,h.revision,h.generation);
                    self.window.in_flight_host_commands=Some((ack,core::mem::take(&mut self.window.resolved_host_commands)));
                }
            }
        }
        Ok(())
