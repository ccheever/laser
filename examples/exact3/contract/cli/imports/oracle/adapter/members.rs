        let mut parts=Vec::new();
        for ((host,component),group) in self.hosts() {
            let owner=&self.units[host].file.components[component];
            for part in group {
                parts.push((owner,part,owner.members.lines[part.line].span));
            }
        }
        let spellings=self.units.iter().map(|u|u.file.members.as_ref()
            .map(|b|b.name.as_bytes()).unwrap_or_default());
        let (ids,_)=key_rows(false,spellings.chain(parts.iter().map(|p|p.0.name.as_bytes())));
        let blocks:Vec<_>=self.units.iter().enumerate().map(|(i,u)|u.file.members.as_ref()
            .map(|_|ids[i]).unwrap_or(u32::MAX)).collect();
        let mut rows=Vec::new();
        for (i,(_,part,_)) in parts.iter().enumerate() {
            rows.extend([u32::try_from(part.unit).unwrap(),ids[blocks.len()+i]]);
        }
        let mut result=vec![0;3*(parts.len()+blocks.len())];
        let n=cli_k::cli_prepare_members(&blocks,&rows,&mut result).unwrap();
        for row in result[..usize::try_from(n).unwrap()].chunks_exact(3) {
            let index=row[1] as usize;
            if row[0]==4 {
                let block=self.units[index].file.members.as_ref().unwrap();
                let message=format!("no `members \"…\"` line in `{}` lists this file, so its members belong to no component: list it in the component's body",block.name);
                errors.push(name_error("contract-members-unlisted", message, block.span));
                continue;
            }
            let (owner,part,span)=parts[index];
            let name=&owner.name;
            let shown=self.shown(part.unit);
            let (code,message,location)=match row[0] {
                1=>{
                    let first=parts[row[2] as usize].2;
                    ("contract-members-twice",format!("{shown} is already listed by the `members` line on line {} of {}: a members file belongs to one component, listed once",first.line,self.shown(first.source_id as usize)),span)
                },
                2=>("contract-members-owner",format!("{shown} has no `members {name}` block: a members file declares the component's members under one"),span),
                3=>{
                    let block=self.units[part.unit].file.members.as_ref().unwrap();
                    ("contract-members-owner",format!("{shown} holds members of `{}`, but `{name}` lists it: its block is `members {name}`",block.name),block.span)
                },
                _=>unreachable!()
            };
            errors.push(name_error(code,message,location));
        }
