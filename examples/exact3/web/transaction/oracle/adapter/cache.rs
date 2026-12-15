#[derive(Default)]
struct TxCacheBridge {
    state:[u32;3],
    rows:Vec<u32>,
    outputs:Vec<ActivationOutput>,
    arms:Vec<Option<BTreeMap<u32,usize>>>,
    cold:Vec<crate::control::ColdControls>,
    head:Vec<String>,
    tabs:Vec<BTreeSet<u32>>,
    mode:Vec<Option<String>>,
    unreachable:Vec<BTreeSet<u32>>,
    viewport:Vec<Vec<(u32,bool)>>,
}
fn intern_tx<T:Eq+Clone>(pool:&mut Vec<T>,value:&T)->u32{
    if let Some(i)=pool.iter().position(|x|x==value){return u32::try_from(i+1).unwrap()}
    pool.push(value.clone());
    u32::try_from(pool.len()).unwrap()
}
impl TxCacheBridge{
    fn marshal(&mut self,k:&ActivationInput)->[u32;19]{
        let mut key=[0;19];
        key[0]=intern_tx(&mut self.arms,&k.route_arms);
        for (i,b) in [k.pattern_cover,k.defer_cover,k.defer_route_links,k.development,k.split_regions,
            k.data_regions,k.literal_regions,k.shared_region_url,k.region_template,k.route_launch,
            k.live_style_choice,k.live_length,k.row_markup_present,k.tx_split,k.release_single_session,
            k.css_sheet_enabled].into_iter().enumerate(){key[1]|=u32::from(b)<<i;}
        key[2]=intern_tx(&mut self.cold,&k.cold);
        key[3]=k.cold_control.map_or(0,|b|1+u32::from(b));
        key[4]=intern_tx(&mut self.head,&k.request_head_html);
        assert_eq!(k.request_head_count,k.request_head_html.len());
        key[5]=k.initial_read as u32;
        key[6]=k.window_baked as u32;
        key[7]=intern_tx(&mut self.tabs,&k.authored_tab_keys);
        key[8]=intern_tx(&mut self.mode,&k.fragment_mode);
        key[9]=intern_tx(&mut self.viewport,&k.viewport_bake_keys);
        key[10]=intern_tx(&mut self.unreachable,&k.unreachable_destructive);
        for (word,bytes) in key[11..].iter_mut().zip(k.tx_constant_derives_hash.chunks_exact(4)){
            *word=u32::from_le_bytes(bytes.try_into().unwrap());
        }
        key
    }
    fn lookup(&mut self,input:&ActivationInput)->Option<ActivationOutput>{
        let key=self.marshal(input);
        let result=transaction_k::web_activation_cache_get(&self.rows,&key,&mut self.state).unwrap();
        assert!(result>=0);
        if result==0{None}else{Some(self.outputs[result as usize-1].clone())}
    }
    fn publish(&mut self,input:&ActivationInput,output:ActivationOutput){
        let key=self.marshal(input);
        let index=u32::try_from(self.outputs.len()+1).unwrap();
        self.rows.resize(index as usize*20,0);
        let result=transaction_k::web_activation_cache_put(&mut self.rows,&key,&mut self.state,index,true,false).unwrap();
        assert_eq!(result,i64::from(index));
        self.outputs.push(output);
    }
}
