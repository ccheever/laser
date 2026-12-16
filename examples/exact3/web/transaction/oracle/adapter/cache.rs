// The two caches have the same K index. Rust owns only the allocation
// behind each loan and the still-opaque provider values.
#[derive(Default)]
struct TxBuffers {
    state:[u32;4],
    rows:Vec<u32>,
    pool:Vec<u8>,
}
impl TxBuffers{
    fn call(&mut self,key:&[u8],activation:&[u8],shape:&[u8],candidate:u32)->(usize,[u32;4]){
        if candidate!=0{
            self.rows.resize(5*(self.state[0] as usize+1),0);
            let end=self.state[3] as usize+key.len()+activation.len()+shape.len();
            self.pool.resize(end,0);
        }
        let mut view=[0;4];
        let code=transaction_k::web_transaction_cache(&mut self.rows,&mut self.pool,key,activation,shape,
            candidate,&mut self.state,&mut view).unwrap();
        (usize::try_from(code).unwrap(),view)
    }
}
fn tx_arms(arms:Option<&BTreeMap<u32,usize>>)->Vec<u8>{
    let mut bytes=vec![u8::from(arms.is_some())];
    if let Some(map)=arms{
        bytes.extend(map.len().to_le_bytes());
        for (id,value) in map{bytes.extend(id.to_le_bytes());bytes.extend(value.to_le_bytes());}
    }
    bytes
}
fn tx_optional(bytes:&mut Vec<u8>,s:Option<&str>){
    bytes.push(u8::from(s.is_some()));
    if let Some(s)=s{bytes.extend(s.len().to_le_bytes());bytes.extend(s.as_bytes());}
}
fn tx_key(k:&ActivationInput)->Vec<u8>{
    let mut bytes=tx_arms(k.route_arms.as_ref());
    let c=&k.cold;
    bytes.extend([k.pattern_cover,k.defer_cover,k.defer_route_links,k.development,k.split_regions,
        k.data_regions,k.literal_regions,k.shared_region_url,k.region_template,k.route_launch,
        k.live_style_choice,k.live_length,k.row_markup_present,k.tx_split,k.release_single_session,
        k.css_sheet_enabled,k.initial_read,k.window_baked,c.routed,c.press,c.control_press,c.reader,
        c.submit,c.mounted_reader,c.mounted,c.discrete,c.choice_reader,c.range_reader,c.calendar_reader,
        c.calendar,c.select_reader,c.checked_reader,c.unread,c.gesture_values,c.single,c.text_inputs,
        c.no_textarea].map(u8::from));
    bytes.push(k.cold_control.map_or(0,|b|1+u8::from(b)));
    tx_optional(&mut bytes,Some(&k.request_head_html));
    bytes.extend(k.request_head_count.to_le_bytes());
    tx_optional(&mut bytes,k.fragment_mode.as_deref());
    for ids in [&k.authored_tab_keys,&k.unreachable_destructive]{
        bytes.extend(ids.len().to_le_bytes());
        for id in ids{bytes.extend(id.to_le_bytes());}
    }
    bytes.extend(k.viewport_bake_keys.len().to_le_bytes());
    for (id,value) in &k.viewport_bake_keys{bytes.extend(id.to_le_bytes());bytes.push(u8::from(*value));}
    bytes.extend(k.tx_constant_derives_hash);
    #[cfg(test)]
    tx_optional(&mut bytes,k.url_leak_seed.as_deref());
    bytes
}
#[derive(Default)]
struct TxCacheBridge {
    storage:TxBuffers,
    outputs:Vec<ActivationOutput>,
}
impl TxCacheBridge{
    fn lookup(&mut self,input:&ActivationInput)->Option<ActivationOutput>{
        let (id,v)=self.storage.call(&tx_key(input),&[],&[],0);
        if id==0{return None}
        let mut out=self.outputs[id-1].clone();
        let text=|a:u32,b:u32|String::from_utf8(self.storage.pool[a as usize..b as usize].to_vec()).unwrap();
        out.activation=text(v[0],v[1]);
        out.shape_data=text(v[1],v[2]);
        Some(out)
    }
    fn publish(&mut self,input:&ActivationInput,mut output:ActivationOutput){
        let index=u32::try_from(self.outputs.len()+1).unwrap();
        let (id,_)=self.storage.call(&tx_key(input),output.activation.as_bytes(),output.shape_data.as_bytes(),index);
        assert_eq!(id,index as usize);
        output.activation=String::new();
        output.shape_data=String::new();
        self.outputs.push(output);
    }
}
