from pathlib import Path as P
import shutil
def adapt(source,dst,replace):
    for p in (source/'src').glob('*.rs'):shutil.copyfile(p,dst/p.name)
    for p in P.cwd().glob('*.wgsl'):shutil.copyfile(p,dst/p.name)
    p=dst/'vortex.rs'
    s=p.read_text()
    fields=['origin_base_r','funnel_shape','sun_dir_density','sun_colour_silver','core_colour_dust_r','dust_colour_dust_h','wall_cloud','haze_colour_enable']
    s=replace(s,'fn default()', 'let mut row=[0.;32]; assert!(k::sky_vortex_default(&mut row).unwrap()); Self{'+','.join(f'{f}:row[{4*i}..{4*i+4}].try_into().unwrap()' for i,f in enumerate(fields))+'}')
    s=s.replace('impl VolumetricVortex {','impl VolumetricVortex { fn row(&self)->[f32;32]{let mut row=[0.;32];'+''.join(f'row[{4*i}..{4*i+4}].copy_from_slice(&self.{f});' for i,f in enumerate(fields))+'row}')
    s=replace(s,'pub fn validate(','''match k::sky_vortex_validate(&self.row()).unwrap(){
     0=>Ok(()),
     1=>Err("VolumetricVortex contains non-finite parameters".into()),
     2=>Err("VolumetricVortex base_radius_m must be positive".into()),
     3=>Err("VolumetricVortex top_radius_m and height_m must be positive".into()),
     4=>Err("VolumetricVortex density must be positive when enabled".into()),
     _=>unreachable!()
    }''')
    s=replace(s,'fn parameters(','''let mut values=[0.;32];
    if k::sky_parameters(&self.row(),&mut values).unwrap()!=0 { self.validate().expect("invalid VolumetricVortex parameters"); }
    for row in values.chunks_exact(4){out.vec4(row.try_into().unwrap());}''')
    p.write_text(s)
    p=dst/'sky.rs'
    s=p.read_text()
    fields={0:('toward_sun',3),3:('sun_illuminance',1),4:('sun_colour',3),7:('sun_disc',1),8:('zenith',3),12:('horizon',3),16:('storm_colour',3),19:('cloud_density',1),20:('horizon_glow_colour',3),23:('horizon_glow',1),24:('origin_xz',2),26:('storm_axis_xz',2),28:('cloud_coverage',1),29:('cloud_scale',1),30:('cloud_speed',1),31:('min_transmittance',1),32:('storm_split',1),33:('cloud_base_m',1),34:('tick_hz',1),35:('cloud_top_m',1),36:('silver_lining',1)}
    put='let mut a=[0.;37];'
    get=[]
    for i,(field,n) in fields.items():
        if n>1:
            put+=f'a[{i}..{i+n}].copy_from_slice(&self.{field});'
            get.append(f'{field}:a[{i}..{i+n}].try_into().unwrap()')
        else:
            put+=f'a[{i}]=self.{field};'
            get.append(f'{field}:a[{i}]')
    s=s.replace('impl StormSky {','impl StormSky {fn row(&self)->[f32;37]{'+put+'a}')
    s=replace(s,'pub fn from_lighting(','''let cs=lighting.cloud_shadow;
    let d=lighting.sun.direction;
    let mut a=[0.;37];
    a[..3].copy_from_slice(&[d.x,d.y,d.z]);
    a[3]=lighting.sun.illuminance;
    a[4..7].copy_from_slice(&lighting.sun.colour);
    a[7]=lighting.environment.sun_disc;
    a[8..11].copy_from_slice(&lighting.environment.zenith);
    a[12..15].copy_from_slice(&lighting.environment.horizon);
    a[24..26].copy_from_slice(&cs.origin_xz);
    a[26..28].copy_from_slice(&cs.storm_axis_xz);
    a[28..35].copy_from_slice(&[cs.coverage,cs.scale,cs.speed,cs.min_transmittance,cs.storm_split,cs.cloud_base_m,cs.tick_hz]);
    assert!(k::sky_light(&mut a).unwrap());
    Self{'''+','.join(get)+'}')
    s=replace(s,'pub fn validate(','''match k::sky_validate(&self.row()).unwrap(){
     0=>(),
     1=>panic!("StormSky requires finite vector and colour parameters"),
     2=>panic!("StormSky requires finite origin_xz and storm_axis_xz"),
     3=>panic!("StormSky requires finite scalar parameters"),
     4=>panic!("StormSky requires 0 < cloud_base_m < cloud_top_m"),
     5=>panic!("StormSky requires non-negative finite cloud_density"),
     6=>panic!("StormSky requires positive finite cloud_scale"),
     7=>panic!("StormSky requires positive finite tick_hz"),
     _=>unreachable!()
    }''')
    s=replace(s,'fn encode(','''let mut b=[0;PAYLOAD_BYTES];
    if k::sky_encode(&self.row(),&mut b).unwrap()!=0 {self.validate();}
    b''')
    s=s.replace('held: Option<(Owner, StormSky)>,','held: Option<Owner>, state:u32,')
    s=replace(s,'fn shader_source()', '''let mut src=vec![0;CLOUD_SHADOW_WGSL.len()+SKY_WGSL.len()+1];
    assert!(k::sky_shader(CLOUD_SHADOW_WGSL.as_bytes(),SKY_WGSL.as_bytes(),&mut src).unwrap());
    String::from_utf8(src).unwrap()''')
    s=s.replace('r.shader_part(1, &[SKY_SHADER_VERSION]);','let mut corners=[0.;6]; let version=k::sky_register(&mut corners).unwrap();assert_eq!(version,SKY_SHADER_VERSION);r.shader_part(1,&[version]);').replace('let corners = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0];','')
    s=replace(s,'fn sync(','''for (owner,value) in changes.of::<StormSky>() {
       let same=self.held.as_ref()==Some(owner);
       let (speed,density)=value.map(|x|(x.cloud_speed,x.cloud_density)).unwrap_or_default();
       let op=k::sky_sync(self.state,out.view().is_some(),value.is_some(),same,speed,density).unwrap();
       if op&768!=0 {
           let bytes=value.unwrap().encode();
           if op&256!=0 {self.payload=Some(out.payload(&bytes));}
           if op&512!=0 {out.update_payload(self.payload.unwrap(),&bytes);}
       }
       if op&1024!=0 {out.remove(self.held.as_ref().unwrap(),0);}
       if op&2048!=0 {
           out.set(owner,0,Draw::new(0).payload(self.payload.unwrap()));
           self.held=Some(owner.clone());
       }
       if op&4096!=0 {out.remove(owner,0);self.held=None;}
       self.state=op&255;
    }''')
    s=replace(s,'fn until(','''let t=k::sky_until(self.state).unwrap();(t!=0).then_some(Tick(t))''')
    s=replace(s,'fn draw(','''if k::sky_draw(role==Role::Color,matches!(pass.target(),PassTarget::Linear(..)),self.pipeline.is_some(),self.triangle.is_some()).unwrap(){
       pass.draw(Batch::new(self.pipeline.unwrap(),self.triangle.unwrap()).keys(0..1));
    }''')
    p.write_text(s)
