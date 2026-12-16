impl Doc {
    fn ids(&mut self,x:&[u32])->u64 {
        self.row(1,3,&x.iter().copied().map(u64::from).collect::<Vec<_>>())
    }
}
impl Wire for Expanded {
    fn put(&self,d:&mut Doc)->u64 {
        let entries:Vec<_>=self.early.iter().map(|&x|d.row(180,0,&[checked_count(x)])).collect();
        let a=[d.put(&self.root),d.put(&self.thunks),d.put(&self.owners),d.put(&self.instances),
            d.put(&self.body_instances),d.ids(&self.state_instances),d.ids(&self.action_instances),
            d.put(&self.curried_args),d.put(&self.region_instances),d.put(&self.owned),d.put(&self.requests),
            d.row(1,0,&entries),d.list(&self.unexpanded.iter().cloned().collect::<Vec<_>>())];
        d.row(115,0,&a)
    }
    fn get(d:&Doc,id:u64)->Self {
        let a=d.fields(id);
        Self{root:d.get(a[0]),thunks:d.get(a[1]),owners:d.get(a[2]),instances:d.get(a[3]),
            body_instances:d.get(a[4]),state_instances:d.get(a[5]),action_instances:d.get(a[6]),
            curried_args:d.get(a[7]),region_instances:d.get(a[8]),owned:d.get(a[9]),requests:d.get(a[10]),
            early:d.fields(a[11]).iter().map(|&x|d.get(d.at(x,0))).collect(),
            unexpanded:d.get::<Vec<String>>(a[12]).into_iter().collect()}
    }
}
