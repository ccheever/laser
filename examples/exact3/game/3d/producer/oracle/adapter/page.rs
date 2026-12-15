#[path="tests/scene/mod.rs"]
mod scene;
use g3_native as k;
use exact_gpu_device::{Frame,encode};
include!("lit_reference.rs");

fn page(mode:u32){
    let mut dst=vec![0;4];
    let mut cursor=k::g3_solids_page(mode,0,&[],&mut dst).unwrap();
    let mut frames=Vec::new();
    for i in 0..cursor.completed{
        let chunk=match (cursor.remaining,i){
            (0,0)=>scene::frames(),
            (1,0)=>{let mut s=scene::solids();s.lamps();scene::frames_with(s)}
            (1,1)=>{let mut s=scene::shadowed_solids();s.lamps();scene::frames_of::<true>(s)}
            (2,0)=>{let mut s=scene::solids();s.cull();scene::frames_with(s)}
            _=>unreachable!()
        };
        frames.extend(chunk);
    }
    let n=frames.len();
    for frame in frames{
        let wire=encode(&frame);
        let size=wire.len();
        let mut row=vec![0;size+4];
        let q=k::g3_map_frame(false,&wire,&mut vec![0;size*2+1024],&mut vec![0;size],&mut row).unwrap();
        assert_eq!(q.status,0);
        assert_eq!(q.detail as usize,size+4);
        dst.resize(dst.len()+row.len(),0);
        cursor=k::g3_solids_page(mode,cursor.detail,&row,&mut dst).unwrap();
        assert_eq!(cursor.status,0);
    }
    let expected=reference(mode);
    assert_eq!(dst.len(),expected.len());
    assert!(dst==expected,"mode {mode} page differs at {:?}",dst.iter().zip(&expected).position(|(a,b)|a!=b));
    println!("checked {mode} {n} {}",dst.len());
}
#[test] fn ordinary(){page(0)}
#[test] fn empty_clusters(){page(1)}
#[test] fn linked_culling(){page(2)}

#[path="tests/integral/mod.rs"]
mod integral;
include!("lighting_inputs.rs");

#[test]
fn fitted_grids(){
    let mut count=0;
    for (steps,angles) in [(24,32),(40,60)]{
        for i in 0..=steps{
            let r=0.045+0.955*i as f64/steps as f64;
            for n in views(angles){
                let mut dst=[0;2];
                assert!(k::g3_solids_glossy(r.to_bits(),n.to_bits(),&mut dst).unwrap());
                let (a,b)=integral::pair(r,n);
                assert_eq!(dst,[a,b].map(f64::to_bits),"{r} {n}");
                count+=1;
            }
        }
    }
    println!("glossy {count}");
}
#[test]
fn energy_grids(){
    let mut count=0;
    for metal in [0.0,1.0]{
        for rough in ROUGHNESS{
            for nv in VIEWS{
                for samples in [SAMPLES,SAMPLES/4]{
                    let expected=integral::albedo(&|l,v|integral::direct(l,v,1.,metal,rough),rough,nv,samples);
                    let actual=integral::albedo(&|l,v|{
                        let mut out=[0;2];
                        let args=[l[0],l[1],l[2],v[0],v[1],v[2],1.,metal,rough].map(f64::to_bits);
                        assert!(k::g3_solids_direct(&args,&mut out).unwrap());
                        f64::from_bits(out[0])+f64::from_bits(out[1])
                    },rough,nv,samples);
                    assert_eq!(actual,expected,"{metal} {rough} {nv} {samples}");
                    count+=1;
                }
            }
        }
    }
    println!("energy {count}");
}
