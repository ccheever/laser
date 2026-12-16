                let (tag,verb)=event.projection();
                let place=if let Sent::Styled(_,_,p)=event {p.as_ref()} else {None};
                let splice=match event {
                    Sent::Inverse(_,index)=>Some(&self.edits[*index].saved().splice),
                    _ if place.is_some()=>k::ses_hosting_splice(&self.k_points.edits,i as u32).unwrap().checked_sub(1)
                        .and_then(|slot|undo::argument_splice(std::slice::from_ref(&self.edits[slot as usize]),i)),
                    _=>None,
                };
                let dispatch=|changed| k::ses_host_replay_step(tag,verb,true,changed,place.is_some(),splice.is_some()).unwrap();
                if let PointReached::Observed(expected)=&points[i+1] {
                    if dispatch(current_url!=expected.0)==1 {
                        Self::replay_url(host,&expected.0)?;
                        let (_,reached)=Self::observe(host)?;
                        remember_releases(&mut released,&reached.1);
                        current_url=reached.0;
                    }
                }
                let action=dispatch(false);
                if action==2 {continue}
                let record=Self::replay_record(event,&released)?;
                let receipt=match action {
                    0=>host.send_journaled(record),
                    3=>JournalReceipt::keep(host.send_inverse(record,splice.unwrap())),
                    4=>JournalReceipt::keep(host.replay_style_at(record,place.unwrap())),
                    _=>unreachable!(),
                };
