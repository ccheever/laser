            let now = waiting.tick(now);
            let mut slot = 0;
            let mut event = 0;
            let mut busy = None;
            let mut pending = None;
            loop {
                let step = k::ses_launch_poll(
                    &mut waiting.q, &mut waiting.rows, slot, event, moved, now,
                ).unwrap();
                slot = step.slot;
                if step.action == 0 { break; }
                let i = (slot - 1) as usize;
                let w = waiting.payload[i].as_ref().unwrap();
                let answer = match step.action {
                    1 => {
                        busy = w.host.as_deref().and_then(|host| handles.blocked_host(host));
                        event = if busy.is_some() { 2 } else { 1 };
                        continue;
                    }
                    2 => {
                        let held = match &w.host {
                            None => match state.holds(&w.until) {
                                Ok(seen) => hosts::Hold::Met(seen),
                                Err(last) => hosts::Hold::Pending(last),
                            },
                            Some(host) => hosts.holds(host, &w.until),
                        };
                        match held {
                            hosts::Hold::Met(seen) => Ok(api::Answer::Held(seen)),
                            hosts::Hold::Refused(why) => Err(why),
                            hosts::Hold::Pending(last) => {
                                pending = Some(last);
                                event = 3;
                                continue;
                            }
                        }
                    }
                    3 => Err(busy.take().unwrap()),
                    4 => {
                        let last = pending.take().unwrap();
                        let message = format!("not within the bound; last seen: {last}");
                        Err(Refused::new(Code::Missed, message))
                    }
                    _ => unreachable!(),
                };
                let checkpoint = w.host.as_deref()
                    .map_or_else(|| state.checkpoint(), |h| hosts.checkpoint(h));
                let _ = w.tell.send(reply(checkpoint, step.seq, answer));
                waiting.payload[i].take();
                event = 4;
            }
