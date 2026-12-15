            let mut free = None;
            let mut best = 4;
            let mut busy = Vec::new();
            let mut foreign = false;
            let mut changed = false;
            for row in &rows {
                if let Some(lease)=leases.iter().find(|l| l.resource==row.resource() && l.alive) {
                    busy.push(lease.contention());
                    foreign |= lease.holder.pid != holder.pid;
                    continue;
                }
                let device=self.device(row,&list)?;
                if let Some((runtime,d))=device {
                    let rank=crate::k::ios_rank(row.idle,now,runtime==pin.runtime,
                        d["deviceTypeIdentifier"]==pin.device_type,d["isAvailable"]==true,
                        row.disposable,d["state"]=="Booted").unwrap();
                    if rank<best {
                        best=rank;
                        free=Some((row,runtime,d));
                    }
                    if rank!=4 { continue }
                }
                changed |= self.reaping(row,device)?;
            }
            match crate::k::ios_reserve(changed,free.is_some(),disposable,fresh,
                !busy.is_empty(),foreign,rows.len().try_into().unwrap()).unwrap() {
                1 => { started=Instant::now(); continue }
                2 => {
                    let (row,_,d)=free.unwrap();
                    if let Some(claim)=self.claim_row(row,holder.clone())? {
                        return Ok((row.clone(),claim,Some(d.clone())))
                    }
                    continue
                }
                3 => {}
                4 => {
                    let (row,runtime,d)=free.unwrap();
                    if self.reaping(row,Some((runtime,d)))? { started=Instant::now(); }
                    continue
                }
                5 => continue,
                status @ (6|7) => {
                    let reason=if busy.is_empty() {
                        "idle devices remain; wait for their cleanup".into()
                    } else {
                        format!("{}; close existing iOS hosts to free a device slot",busy.join("; "))
                    };
                    return Err(TakeError::Occupied{
                        message:format!("simulator pool limit {LIMIT}: {reason}"),
                        foreign:status==6
                    })
                }
                _ => unreachable!()
            }
