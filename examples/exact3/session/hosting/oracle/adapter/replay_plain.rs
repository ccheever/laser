            let (tag,verb)=sent.projection();
            let place=if let Sent::Styled(_,_,p)=sent {p.as_ref()} else {None};
            let action=k::ses_host_replay_step(tag,verb,false,false,place.is_some(),false).unwrap();
            if action==2 {continue}
            let record=Self::replay_record(sent,&released)?;
            let receipt=match action {
                0=>candidate.send_journaled(record),
                4=>JournalReceipt::keep(candidate.staged_at()
                    .ok_or("The carrier cannot replay a selected style edit")?
                    .replay_style_at(record,place.unwrap())),
                _=>unreachable!(),
            };
