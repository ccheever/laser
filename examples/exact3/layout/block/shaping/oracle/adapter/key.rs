fn wide(x:u64)->[u32;2]{[x as u32,(x>>32) as u32]}
fn command(op:u32,k:PreparedCacheKey,cost:usize)->[u32;17]{
    let [a,b]=wide(k.block_epoch.0);
    let [c,d]=wide(k.text_digest);
    let [e,f]=wide(k.source_len as u64);
    let [g,h]=wide(k.env_revision);
    let [i,j]=wide(k.tab_size_bits);
    let [m,n]=wide(cost as u64);
    [op,k.block_node.index,k.block_node.generation,k.run_index,a,b,c,d,e,f,g,h,k.direction as u32,i,j,m,n]
}
fn mix_input(h:u64,n:NodeKey,e:Epoch,v:Option<exact_layout::TextVersion>)->[u32;10]{
    let [a,b]=wide(h);
    let [c,d]=wide(e.0);
    let [i,j]=wide(v.map_or(0,|x|x.0));
    [1,a,b,n.index,n.generation,c,d,v.is_some() as u32,i,j]
}
