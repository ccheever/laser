    // K selects every probe and emits physical spans or distinct prefixes.
    // This bridge only reads the current directory in response to requests.
    fn planned(&self, low:u64, high:u64, prefixes:bool) -> impl Iterator<Item=(u32,u32)> + '_ {
        use crate::rc_native as k;
        let mut s=[0u64;20];
        #[cfg(test)]
        let force=self.search_full_chunks;
        #[cfg(not(test))]
        let force=false;
        let mut code=k::rc_list_query(&mut s,self.count().try_into().unwrap(),low,high,prefixes,force).unwrap();
        std::iter::from_fn(move || loop {
            let mut output=None;
            let (mut id,mut count,mut first,mut last,mut key)=(0,0,0,0,0);
            match code {
                0=>return None,
                1=>last=self.key(s[1] as usize,self.width(s[1] as usize) as usize-1),
                2=>{
                    let c=&self.chunk(s[1] as usize);
                    id=c.id;
                    count=self.width(s[1] as usize);
                    first=self.key(s[1] as usize,0);
                    last=self.key(s[1] as usize,count as usize-1);
                },
                3|5=>key=self.key(s[1] as usize,s[2] as usize),
                4|6=>output=Some((s[18] as u32,s[19] as u32)),
                _=>unreachable!("invalid order query"),
            }
            #[cfg(debug_assertions)]
            let old=(s[8],s[9]);
            code=k::rc_list_answer(&mut s,id,count,first,last,key).unwrap();
            #[cfg(debug_assertions)]
            {
                self.planning_steps.set(self.planning_steps.get()+(s[8]-old.0));
                self.span_searches.set(self.span_searches.get()+(s[9]-old.1));
            }
            if output.is_some(){return output;}
        })
    }

    pub fn prefixes(list:Option<&Self>) -> impl Iterator<Item=u32> + '_ {
        list.into_iter().flat_map(|l| l.planned(0,0,true)).map(|p|p.0)
    }
    pub fn spans(&self,keys:&Range<u64>)->Vec<(u32,u32)> {
        self.planned(keys.start,keys.end,false).collect()
    }
