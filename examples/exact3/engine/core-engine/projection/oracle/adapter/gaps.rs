            let flags=ids.iter().map(|c|holds_change.contains(c) as u8 | ((created.contains(c) as u8)<<1)).collect::<Vec<_>>();
            let retired=old.iter().map(|&n|numbers.id(n).is_some_and(|id|removed.contains(&id)) as u8).collect::<Vec<_>>();
            let mut places=vec![0;new.len()];
            let mut weights=vec![0;new.len()];
            let mut stay=vec![0;new.len()];
            let mut gaps=vec![0;4*(new.len()+1)];
            #[cfg(test)]
            let force=self.defects.one_splice;
            #[cfg(not(test))]
            let force=false;
            let count=ce_bindings::ce_projection_gaps(old,&new,&retired,&flags,force,
                &mut places,&mut weights,&mut stay,&mut gaps).unwrap();
            if count==u32::MAX {return Ok(None);}
            let mut run=Run{x,ix,depth:depth(x),ids,splices:Vec::with_capacity(count as usize)};
            for gap in gaps[..4*count as usize].chunks_exact(4) {
                let (a,b,c,d)=(gap[0] as usize,gap[1] as usize,gap[2] as usize,gap[3] as usize);
                let (start,stop)=if a!=b {
                    (at(id_of(old[a])?)?,end(old[b-1])?)
                } else if c!=0 {
                    let after=end(new[c-1])?;
                    (after,after)
                } else {(ix+1,ix+1)};
                let mut parts=Vec::with_capacity(d-c);
                for j in c..d {
                    let id=run.ids[j];
                    parts.push(if flags[j]&2!=0 {Slot::Created(id)}
                        else {Slot::Held(at(id)?..end(new[j])?)});
                }
                run.splices.push((start,stop,parts));
            }
            runs.push(run);
        }
