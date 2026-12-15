        let mut a=vec![replies.live as u32,crate::static_pages::has_static_pages(plan) as u32];
        for (&site,reader) in &self.readers {
            a.extend([site as u32,reader.live_only as u32,answer(plan,reader).is_some() as u32]);
        }
        let actions=crate::shapes_bridge::emit(45,&a,&[]);
        if let Some((id,message))=actions[1..].split_once(':'){
            let site=id.parse().unwrap();
            if actions.starts_with('N'){self.readers.remove(&site);}
            return Err(refusal(site,message,map,app));
        }
        for id in actions[1..].split_terminator(','){
            let site=id.parse().unwrap();
            let reader=self.readers.remove(&site).unwrap();
            replies.select_reader(site,reader.text);
        }
        Ok(())
