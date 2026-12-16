                let capability=(asked.epoch,asked.ticket);
                let slot=k::SesAsked {epoch:asked.epoch,ticket:asked.ticket,source:1,args:1,saved:asked.saved.is_some() as u32};
                let active=faults.is_some();
                let live=!active || slot.saved!=0 || state.test_live(asked.ticket);
                let configured=carried.is_some();
                let route=|sent|k::ses_launch_ask(&slot,active,live,sent,configured).unwrap();
                match route(false) {
                    1=>return vec![(capability,asked.saved.unwrap())],
                    2=>return vec![],
                    _=>{}
                }
                if let Some(faults)=faults {
                    let mut table=faults.lock();
                    let sent=table.deliver(&asked.source,None,|reply|state.test_delivery(asked.ticket,reply));
                    if route(sent)==2 {return vec![];}
                    table.carrier_asks+=usize::from(configured);
                }
                if route(false)==3 {
                    let why="no app carrier is configured; start the session with the app's data carrier";
                    return vec![(capability,carried::failed(&asked.source,why))];
                }
                let carrier=carried.as_mut().unwrap();
