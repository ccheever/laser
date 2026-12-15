        let mut request = 0;
        let mut ok = true;
        let mut failure = None;
        loop {
            request = k::sw_transport(candidate_tag,request,ok).unwrap();
            let io = match request {
                1 => {
                    let Candidate::Source(write) = &candidate else { unreachable!() };
                    ok = (write.claim)();
                    continue
                }
                2 => {
                    let Candidate::Design(write) = &candidate else { unreachable!() };
                    ok = (write.claim)();
                    continue
                }
                3 => self.input.write_all(&line),
                4 => self.input.flush(),
                5 => break,
                6 => return Ok(exact_session_host::superseded_edit(
                    self.at,record.verb().expect("edit verb"))),
                7 => break,
                _ => unreachable!()
            };
            failure = io.err().map(|e|e.to_string());
            ok = failure.is_none();
        }
