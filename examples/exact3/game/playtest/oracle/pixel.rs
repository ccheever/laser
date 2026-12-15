include!(concat!(env!("WORK"),"/pixel.rs"));
pub fn run(){
    let session=PlaytestSession::<CounterGame,_>::new(CounterArgs{start:5},7,id_v1(),CounterAdapter).unwrap();
    let (scene,_)=CounterAdapter.build_id_scene(&session.sim().world(),ViewId(0)).unwrap();
    let item=&scene.items[0];
    let mut row=vec![];
    for v in &item.vertices{
        for x in v.position.into_iter().chain(v.uv){row.extend(x.to_le_bytes());}
    }
    for x in item.mvp.as_flattened(){row.extend(x.to_le_bytes());}
    for i in &item.indices{row.extend(i.to_le_bytes());}
    for y in 0..=scene.height{
        for x in 0..=scene.width{
            match session.pick_pixel(x,y,ViewId(0)){
                Ok(r)=>row.push(r.id.unwrap_or_default() as u8),
                Err(crate::PlaytestError::InputRefused(_))=>row.push(255),
                Err(e)=>panic!("{e}")
            }
        }
    }
    crate::emit("pixel",&row);
}
