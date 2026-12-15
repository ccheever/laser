use exact_game_core::math::{Pose as RawPose, Quat as RawQuat, Vec2 as RawVec2};

fn endpoint(camera:&Camera) -> [u32;15] {
    let RawPose{translation:t,rotation:q,scale:s}=camera.pose;
    let (tag,size,near)=match camera.lens {
        Lens::Orthographic{height,..} => (0,height,0.),
        Lens::Perspective{fov_y,near,..} => (1,fov_y,near),
        _=>unreachable!(),
    };
    let shift=camera.lens.shift();
    let mut row=[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z,0.,size,near,shift.x,shift.y].map(f32::to_bits);
    row[10]=tag;
    row
}

fn request(now:&Camera,before:Option<&Camera>,surface:[u32;2],phase:f32,active:bool,pixel:Option<PixelView>,fault:u8)->[u32;39] {
    let mut a=[0;39];
    a[..15].copy_from_slice(&endpoint(now));
    a[15..30].copy_from_slice(&endpoint(before.unwrap_or(now)));
    a[30]=phase.to_bits();
    a[31..33].copy_from_slice(&surface);
    a[33]=active as u32;
    if let Some(p)=pixel {
        a[33..38].copy_from_slice(&[2,p.virtual_size[0],p.virtual_size[1],p.integer_scale as u32,p.snapping as u32]);
    }
    a[38]=fault as u32;
    a
}
fn view_words(v:&ViewMath)->[u32;26] {
    let t=v.camera_translation();
    let mut row=[0;26];
    row[..16].copy_from_slice(&v.matrix().map(f32::to_bits));
    row[16..20].copy_from_slice(&v.viewport());
    row[20..22].copy_from_slice(&v.virtual_size());
    row[22..25].copy_from_slice(&[t.x,t.y,t.z].map(f32::to_bits));
    row[25]=v.snapping() as u32;
    row
}
fn query(p:Vec3,a:Vec3,f:f32,snap:bool,pair:bool)->[u32;9] {
    let mut row=[p.x,p.y,p.z,a.x,a.y,a.z,f,0.,0.].map(f32::to_bits);
    row[7]=snap as u32;
    row[8]=pair as u32;
    row
}
