// Drive exactly the transfer adapter used by the renderer. The oracle
// uses the original loops and Format methods harvested by original.py.
mod io {
    use super::{k,Format};
    type LayerWrite=k::RcLayerWrite;
    include!(concat!(env!("OUT_DIR"),"/transfer.rs"));

    include!(concat!(env!("OUT_DIR"),"/overflow.rs"));
    pub fn compare(limit:usize) -> (usize,usize,usize) {
        use super::{Array,Host,Gpu,retained,upload,step};
        let mut seed=0x1329178bu32;
        let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
        let mut transfers=0;
        let mut matches=0;
        let mut refused=0;
        for i in 0..limit {
            let fmt=[Format::Rgba8Unorm,Format::Bc7RgbaUnorm,Format::R8Unorm][i%3];
            let (b,_)=fmt.block_size();
            let width=(1+(next()>>30))*b;
            let height=(1+(next()>>30))*b;
            let x=(next()>>31)*b;
            let y=(next()>>31)*b;
            let base=(next()>>26) as usize;
            let array=Array{size:[width+x+b,height+y],format:fmt,layers:2,levels:3};
            let pitch=fmt.row_bytes(width) as u32;
            let n=fmt.block_rows(height);
            let bound=(1+(next()>>30))*pitch;
            let len=(pitch*n) as usize;
            let src:[u8;256]=std::array::from_fn(|j|(i+j*17) as u8);
            let mut a=[0xceu8;640];
            let mut d=a;
            let raw=super::LayerWrite{slot:0,array:1,layer:i as u32%2,mip:i as u32%3,rect:[x,y,width,height],row:0};
            let w=LayerWrite{slot:0,array:1,layer:raw.layer,mip:raw.mip,x,y,width,height,row:0};
            let oracle=Host{gpu:Gpu{bound}};
            let rgba=&src[..len];
            assert_eq!(k::rc_layer_accept(&w,fmt as u32,array.size[0],array.size[1],2,3,bound,len as u64).unwrap(),oracle.accepts(&array,raw,rgba),"accept {i} {w:?}");
            retained(&array,raw.rect,base,&mut a,rgba);
            transfer(&w,fmt,array.size[0],base,n,false,false,rgba,&mut d);
            assert_eq!(a,d,"retained {i} {w:?}");
            let mut q=[LayerWrite::default()];
            let s=k::rc_assets_store(&mut q,0,&w,i as u64).unwrap();
            assert_eq!((q[0],s.count,s.epoch),(w,1,i as u64+1));
            let mut job=k::RcAssetsUpload{room:bound,..Default::default()};
            assert_eq!(k::rc_assets_begin(&mut job,&w,fmt as u32,bound,false,true).unwrap(),1,"begin {i}");
            let result=step(&array,raw,bound,false);
            assert_eq!([job.rows,job.pitch,job.length,job.top,job.height,job.remaining,job.next,u32::from(job.next==job.total)],result,"plan {i} {w:?}");
            let mut out=[0u8;256];
            let first=next()>>31==0;
            transfer(&w,fmt,array.size[0],base,job.rows,true,first,&d,&mut out);
            assert_eq!(&out[..job.length as usize],upload(&array,raw,job.rows,first,base,&a),"upload {i} {w:?}");
            assert!(k::rc_assets_publish(&mut job,&mut q,0).unwrap());
            let closed=k::rc_assets_close(&job,&mut q,s.epoch,false).unwrap();
            assert_eq!((closed.count,closed.epoch),(1-result[7],i as u64+2));
            transfers+=1;
            let mut left=[0u8;24];
            let bytes=(next() as u64).to_le_bytes();
            left[..8].copy_from_slice(&bytes);
            let mut right=left;
            if i%2==0 {right[(next()%24) as usize]^=1;}
            let a=&left[..(next()%25) as usize];
            let b=&right[..if i%3==0 {(next()%25) as usize} else {a.len()}];
            assert_eq!(k::rc_assets_name(a,b).unwrap(),a==b,"name {i} {a:?} {b:?}");
            matches+=usize::from(a==b);
            refused+=usize::from(a!=b);
        }
        (transfers,matches,refused)
    }
}
