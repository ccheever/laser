// Compare a per-view table of static names using the same OrderedMap
// as Gpu::named, with generation-bearing view tokens in place of textures.
use exact_game_core::data::OrderedMap;
pub fn trace(mask:u32)->Vec<u32>{
    let names=["","a","ab","abc","b","z","é"];
    let mut rows=OrderedMap::new();
    let mut out=vec![mask];
    for i in [3,0,5,1,6,2,4]{
        if mask&(1<<i)!=0{rows.insert(names[i],11+i as u32);}
    }
    for key in names{
        out.push(rows.get(&key).copied().unwrap_or(u32::MAX));
    }
    for (name,token) in rows.drain(){
        out.push(name.len() as u32);
        out.push(token);
    }
    out
}
