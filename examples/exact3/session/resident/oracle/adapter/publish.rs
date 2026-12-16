            Ok((seen, mounts, fresh.finish_journal_replay(), board))
        })();
        // Prepare the exact reset output loan. Only the appended marker
        // is read back. Earlier typed calls keep their original storage.
        let (seen, reset) = outcome.as_ref().map(|(s,_,r,_)| (*s,*r)).unwrap_or_default();
        let revisions = resident_k::SesRevisions { engine: seen.engine, presented: seen.presented, applied: 0 };
        let mut between = vec![resident_k::SesResidentCall::default(); cursor + usize::from(reset)];
        let decision = resident_k::ses_resident_publish(&mut self.engines, serial,
            self.journal.len().try_into().unwrap(), self.between.len().try_into().unwrap(),
            n.try_into().unwrap(), cursor.try_into().unwrap(), self.digests[n],
            &revisions, outcome.is_ok(), reset, &mut between).unwrap();
        let release = decision.release;
        assert_eq!(release.op, 49);
        assert_ne!(release.serial, 0, "no disposal authorized");
        if release.resource == slot {
            assert_eq!(decision.code, 5);
            drop(books);
            drop(fresh);
            self.acknowledge_drop(&release);
            return Err(outcome.err().unwrap_or_else(|| not("replay comparison failed".into())));
        }
        assert_eq!((decision.code, release.resource), (0, live));
        let (_, mounts, _, board) = outcome.expect("published a refused engine");
