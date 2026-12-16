            let prior = self.digests[self.journal.len()];
            let event = matches!(entry, Entry::Event(..));
            let clock = matches!(entry, Entry::Event(Event::Clock { .. }, _));
            let point = resident_k::ses_resident_advance(prior.turns, prior.digest, event, clock, refused,
                entry.resident_input().as_bytes()).unwrap();
            self.digests.push(point);
