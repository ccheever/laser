        let mode = if matches!(record,Record::SetToken { .. }) { 8 } else { 7 };
        let mut offer = Offer::new(mode);
        assert_eq!(offer.op(),4);
        let ready = carrier.ready();
        match offer.finish(u32::from(ready.is_err()),0) {
            24 => return Err(refused(ready.unwrap_err())),
            1 => (),
            _ => unreachable!(),
        }
        let stage = crate::edit::stage_text_for(&path,&before,&after,carrier.edit_holder().clone());
        let status = match &stage { Ok(_) => 0, Err(WriteError::Moved(_)) => 2, Err(_) => 1 };
        let staged = match offer.finish(status,0) {
            25 => return source_moved(self.at,&place.file,&undid,None),
            24 => return Err(refused(String::from(stage.err().unwrap()))),
            5 => stage.ok().unwrap(),
            _ => unreachable!(),
        };
        let mut taken = carrier.send_inverse(record.clone(),&inverse.splice);
        let sent = match offer.answer(&taken) {
            6 => Sent::ReopenedToken(record,self.released.len()),
            7 => Sent::Inverse(record,self.edits.len()),
            22 => return style::edit_refused(self.at,style::protocol_refusal("undo",taken.result.as_ref().unwrap())),
            21 => return style::edit_refused(self.at,*taken.result.unwrap_err()),
            _ => unreachable!(),
        };
        let prior = self.journal.len();
        let committed = self.commit_offer(staged,sent,&mut taken,UndoEdit::Splice(inverse));
        self.shift_selection(prior,&before,&after,&place);
        let status = match &committed {
            Err(OfferError::Write{error:WriteError::Moved(_),..}) => 2,
            Err(_) => 1,
            Ok(()) => 0,
        };
        match offer.finish(status,0) {
            25 => {
                let Err(OfferError::Write{recovery,..})=committed else { unreachable!() };
                return source_moved(self.at,&place.file,&undid,recovery.as_deref());
            }
            24 => return Err(committed.unwrap_err().into()),
            20 => (),
            _ => unreachable!(),
        }
