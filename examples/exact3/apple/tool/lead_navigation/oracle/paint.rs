//! Exercise the original PNG reader and the paint loop using an explicit clock.
#![allow(dead_code)]
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf}};
mod capture {
    use super::*;
    // HELPERS
    pub fn sample(path:&Path,width:usize,height:usize,channels:usize,pixels:&[u8]){
        let image=Screenshot::open(path);
        assert_eq!(image.pixels,pixels);
        for (x,y,w,h,scale) in [
            (0,0,256,256,1),(-63,-65,177,189,2),(30,32,77,41,3),
            (64,64,0,64,1),(63,127,128,64,1),(256,256,512,512,2),
            (-2048,65,128,33,1),(64,65,-1,-64,2),(0,0,512,512,1)
        ] {
            let frame=[x,y,w,h].map(|n|n as f64/64.);
            for shown in [false,true] {
                let mut state=json!({"labels":[{"frame":frame,"shown":shown,"text":"A"}]});
                read_presented_pixels(path,scale as f64,&mut state);
                let observed=&state["labels"][0];
                let rgb=observed["presentedRGB"].clone();
                assert_eq!(observed["presentedInk"],observed["ink"]);
                let expected=json!({"texts":["A"],"paint":rgb});
                let ready=root_paint_is_ready(&state,&expected,scale as f64,&image);
                println!("{}",json!(["sample",width,height,channels,pixels,x,y,w,h,scale,shown,rgb,observed["ink"],ready]));
            }
        }
    }
    pub fn compare(){
        for a in [0,20,21,125,234,235,255] {
            for b in [0,20,21,105,125,145,234,235,255] {
                for channel in 0..3 {
                    let mut wanted=[a;3];
                    wanted[channel]=b;
                    println!("{}",json!(["near",[a,a,a],wanted,near([a;3],wanted)]));
                }
            }
        }
    }
    pub fn run(delay:Option<usize>,frames:&[[u32;5]],checkpoint:&Path,log:&mut Vec<String>)->Result<Option<String>,String>{
        let index=2;
        let mut next=frames.iter();
        // HOLD
        loop {
            let [r,g,b,ready,time]=*next.next().unwrap();
            let shot=Screenshot{width:1,height:1,channels:3,pixels:vec![r as u8,g as u8,b as u8]};
            let path=String::from("last");
            let is_ready=ready==1;
            // LOOP
        }
    }
}
fn main() {
    let path=Path::new("image.png");
    let mut seed=123456789u32;
    for (w,h,c) in [(1,1,3),(2,4,4),(5,4,3),(6,6,4),(8,7,3),(7,8,4)] {
        let mut data=vec![0;w*h*c];
        for n in &mut data {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); *n=(seed>>24) as u8;}
        if w==5 {
            data.fill(100);
            data[0]=30; data[3]=29; data[6]=170; data[9]=171;
        }
        let mut encoder=png::Encoder::new(fs::File::create(path).unwrap(),w as u32,h as u32);
        encoder.set_color(if c==3{png::ColorType::Rgb}else{png::ColorType::Rgba});
        encoder.write_header().unwrap().write_image_data(&data).unwrap();
        capture::sample(path,w,h,c,&data);
    }
    capture::compare();
    let checkpoint=Path::new("walk.2");
    let permit=checkpoint.with_extension("2.paint-ready");
    for held in [true,false] {
        for first in [[255,0,255],[254,0,255],[255,1,255],[255,0,254],[0,0,0]] {
            for ready in [0,1] {
                if held && ready==1 && first==[255,0,255] {continue}
                for time in [0,9999,10000,10001] {
                    let frames=[[first[0],first[1],first[2],ready,time],[255,0,255,0,9999],[0,0,0,1,10000]];
                    let mut log=vec![];
                    let result=capture::run(held.then_some(2),&frames,checkpoint,&mut log);
                    log.push(match result {Err(s)=>s,Ok(s)=>s.unwrap()});
                    if permit.exists(){fs::remove_file(&permit).unwrap()}
                    println!("{}",json!(["capture",held,frames,checkpoint,log]));
                }
            }
        }
    }
}
