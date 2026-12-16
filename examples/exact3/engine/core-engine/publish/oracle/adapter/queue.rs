struct Behind {
    queue: k::host::Session,
    #[cfg(test)]
    forgets: bool,
}
impl Default for Behind {
    fn default() -> Self {
        let mut queue=k::host::Session::new(1).unwrap();
        queue.create(0).unwrap();
        Self {queue, #[cfg(test)] forgets:false}
    }
}

fn malformed()->String { "a published revision names rows it does not hold".into() }

impl Behind {
    fn retain(&mut self,r:&Revision)->Result<(),String>{
        let h=r.header;
        let mut m=vec![h.session,u64::from(h.generation),h.revision,h.base,u64::from(h.schema),h.tables,
            u64::from(h.roots),r.removals.len() as u64,r.nodes.len() as u64,r.entries.len() as u64];
        for x in &r.removals {m.extend([x.key,x.table as u64]);}
        for n in &r.nodes {
            m.push(n.key());
            m.extend([n.kind,n.flags,n.x.to_bits(),n.y.to_bits(),n.width.to_bits(),n.height.to_bits(),
                n.children_offset,n.children_count].map(u64::from));
        }
        for e in &r.entries {
            m.push(e.visit);
            m.extend([e.node,e.outlet,e.order,e.presentation,e.route,e.modal_group,e.column,
                e.url_offset,e.url_count].map(u64::from));
        }
        self.queue.retain(0,&m,&r.children,&r.utf8).unwrap().then_some(()).ok_or_else(malformed)
    }

    fn read(&mut self,i:u32)->Result<Revision,String>{
        let mut data=vec![0;self.queue.extent(0,i).unwrap() as usize];
        if !self.queue.read(0,i,&mut data).unwrap(){return Err(malformed());}
        Self::unpack(&data,self.queue.raw(0,i).unwrap())
    }
    fn unpack(data:&[u64],raw:bool)->Result<Revision,String>{
        let mut words=data.iter().copied();
        let mut next=||words.next().ok_or_else(malformed);
        let h=Header {session:next()?,generation:next()? as _,revision:next()?,base:next()?,
            schema:next()? as _,tables:next()?,roots:next()? as _,whole:0};
        let mut r=Revision{header:h,..Default::default()};
        let (cuts,nodes,entries)=(next()?,next()?,next()?);
        if !raw {for _ in 0..h.roots {r.children.push(next()? as _);}}
        for _ in 0..cuts {r.removals.push(Removal::new(next()?,next()? as _));}
        for _ in 0..nodes {
            let id=next()?;
            let mut n=Node::new(id as _, (id>>32) as _, next()? as _,next()? as _,
                f32::from_bits(next()? as _), f32::from_bits(next()? as _),
                f32::from_bits(next()? as _), f32::from_bits(next()? as _));
            n.children_offset=if raw {next()? as _} else {r.children.len() as _};
            n.children_count=next()? as _;
            if !raw {for _ in 0..n.children_count {r.children.push(next()? as _);}}
            r.nodes.push(n);
        }
        for _ in 0..entries {
            let mut e=Entry::new(next()?,next()? as _,next()? as _,next()? as _,next()? as _,
                next()? as _,next()? as _,next()? as _);
            e.url_offset=if raw {next()? as _} else {r.utf8.len() as _};
            e.url_count=next()? as _;
            if !raw {for _ in 0..e.url_count {r.utf8.push(next()? as _);}}
            r.entries.push(e);
        }
        if raw {
            let size=next()?;
            for _ in 0..size {r.children.push(next()? as _);}
            r.utf8.extend(words.by_ref().map(|b| b as u8));
        }
        if words.next().is_some(){return Err(malformed());}
        Ok(r)
    }
    fn each(&mut self,snapshot:&mut Snapshot)->Result<(),String>{
        for i in 0..self.queue.pending(0).unwrap(){ snapshot.apply(&self.read(i)?)?; }
        Ok(())
    }

    fn folded(&mut self,snapshot:&mut Snapshot)->Result<(),String>{
        #[cfg(debug_assertions)]
        let one_by_one = {
            let mut check = snapshot.clone();
            self.each(&mut check)?;
            check
        };
        let node=Table::Node as u32;
        let grant=self.queue.prepare(0,node,Table::Entry as u32).unwrap();
        if grant==0 {return Err(malformed());}
        let mut queries=vec![0;2*(grant as usize-1)];
        let room=self.queue.requests(0,&mut queries).unwrap();
        if room==0 {return Err(malformed());}
        for q in queries.chunks_exact_mut(2) {
            let held=if q[0]==u64::from(node){snapshot.item(q[1] as u32).map(|i|i.node.key())}
                     else {snapshot.entry(q[1]).map(|e|e.visit)};
            q[0]=u64::from(held.is_some());
            q[1]=held.unwrap_or(0);
        }
        #[cfg(test)] let forgets=self.forgets;
        #[cfg(not(test))] let forgets=false;
        let mut data=vec![0;room as usize];
        let n=self.queue.merge(0,snapshot.header.revision,&queries,forgets,&mut data).unwrap();
        if n==0 {return Err(malformed());}
        snapshot.apply(&Self::unpack(&data[..n as usize],false)?)?;
