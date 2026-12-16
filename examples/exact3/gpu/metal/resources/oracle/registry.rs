#![allow(dead_code,unused_imports,private_interfaces)]
mod gm_resource_registry { include!("abi/gm_resource_registry.rs"); }
use gm_resource_registry as k;
#[derive(Debug,Clone,Copy)]
struct ShaderKey([u8;32]);
#[derive(Debug,Clone,Copy,PartialEq)]
enum Stages { Vertex, Fragment, VertexFragment, Compute }
struct MetalStageSlots { stage: Stages, entry_wgsl: String }
struct ShaderEntryReflection { stage: Stages, name: String }
struct Reflection { entries: Vec<ShaderEntryReflection> }
struct BakedMetalVariant { reflection: Reflection, stages: Vec<MetalStageSlots> }
// ORIGINAL STAGE
#[derive(Debug,Clone,Copy)]
enum VertexFormat {Float32,Float32x2,Float32x3,Float32x4,Uint32,Unorm8x4}
#[derive(Debug,Clone,Copy)]
enum VertexStep {Vertex,Instance}
#[derive(Debug)]
struct VertexLayout { stride:u64, step:VertexStep, attributes:Vec<VertexAttribute> }
#[derive(Debug)]
struct VertexAttribute { format:VertexFormat, offset:u64, location:u32 }
// ORIGINAL HASH
// PIPELINE_KEY
// ADAPTER
fn message(tag:u32, shader_key: ShaderKey, layout:[u8;32]) -> String {
    let key=(shader_key,layout);
    match tag {
        // MESSAGES
        _=>unreachable!(),
    }
}
fn literal(s:&[u8])->String {
    let mut out=String::from("b\"");
    for b in s {
        if (32..127).contains(b) && !matches!(b,34|92) { out.push(*b as char); }
        else {out.push_str(&format!("\\x{b:02x}"))}
    }
    out.push('"');
    out
}
fn main(){
    let Some(count)=std::env::args().nth(1) else {
        for tag in 0..=12 {
            for byte in [0,9,10,99,100,255] {
                let s=message(tag,ShaderKey([byte;32]),[255-byte;32]);
                println!("gm_reason_case(tag: {tag},byte: {byte},expected: {})",literal(s.as_bytes()));
                if tag!=10 && tag!=11 {break}
            }
        }
        for value in [0u64,1,u32::MAX as u64-1,u32::MAX as u64,1<<32,(1<<32)+1,u64::MAX] {
            let narrow=u32::try_from(value);
            println!("gm_width_case(value: {value},valid: {},expected: {})",narrow.is_ok(),narrow.unwrap_or(42));
        }
        let empty=vertex_layouts_digest(&[]);
        println!("gm_digest_case(empty: true,stride: 0,step: 0,format: 0,offset: 0,location: 0,expected: {})",literal(&empty));
        for (i,format) in [VertexFormat::Float32,VertexFormat::Float32x2,VertexFormat::Float32x3,VertexFormat::Float32x4,VertexFormat::Uint32,VertexFormat::Unorm8x4].into_iter().enumerate() {
            for (j,step) in [VertexStep::Vertex,VertexStep::Instance].into_iter().enumerate() {
                let stride=u64::MAX-i as u64;
                let offset=0x0102030405060708+i as u64;
                let location=u32::MAX-j as u32;
                let hash=vertex_layouts_digest(&[VertexLayout{stride,step,attributes:vec![VertexAttribute{format,offset,location}]}]);
                println!("gm_digest_case(empty: false,stride: {stride},step: {j},format: {i},offset: {offset},location: {location},expected: {})",literal(&hash));
            }
        }
        return
    };
    let n=if count=="generated" {1_000_000} else {count.parse::<usize>().unwrap()};
    let mut seed=0x167ad77b325de7abu64;
    let mut next=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let stages=[Stages::Vertex,Stages::Fragment,Stages::VertexFragment,Stages::Compute];
    let names=["","\0","v","ß","长","v\0","v2"];
    let mut previous:Option<(([u8;32],PipelineKey),Vec<u8>)> = None;
    for i in 0..n {
        let width=if i%2==0 {next()} else {next()>>32};
        assert_eq!(resource_width(width as usize).ok(),u32::try_from(width).ok(),"width {width}");
        let layouts=(0..next()%4).map(|_| VertexLayout{
            stride:next(),step:[VertexStep::Vertex,VertexStep::Instance][next() as usize%2],
            attributes:(0..next()%5).map(|_| VertexAttribute{
                offset:next(),location:next() as u32,
                format:[VertexFormat::Float32,VertexFormat::Float32x2,VertexFormat::Float32x3,VertexFormat::Float32x4,VertexFormat::Uint32,VertexFormat::Unorm8x4][next() as usize%6],
            }).collect()
        }).collect::<Vec<_>>();
        assert_eq!(layout_digest(&layouts),vertex_layouts_digest(&layouts),"i={i} {layouts:?}");
        let shader=std::array::from_fn(|_|next() as u8);
        let layout=std::array::from_fn(|_|next() as u8);
        let tag=if i%3==0 {(i%13) as u32} else {10+(i%2) as u32};
        assert_eq!(diagnostic(tag,&shader,&layout),message(tag,ShaderKey(shader),layout),"i={i} {shader:?} {layout:?}");
        let name=["","a","a\0","λ","😸"][i/64%5];
        let vertex=if i%500==0 {"λ".repeat(1100)} else {name.into()};
        let fragment=(i%3!=0).then(|| if i%501==0 {"💡".repeat(260)} else {name.to_owned()});
        let seal=if i%100==0 {shader} else {[0;32]};
        let samples=1<<(i/32%3);
        let depth=(i/16%2==0).then_some(252);
        let mask=next() as u32;
        let fmt=next();
        let blend=(i%2==1).then_some(([0,1,2],[3,4,5]));
        let num=if i%101==0 {33} else {i%4};
        let target=k::GmTargetKey{format:fmt,mask,blend:blend.is_some() as u32,
            src_rgb:0,dst_rgb:1,op_rgb:2,src_alpha:3,dst_alpha:4,op_alpha:5};
        let bytes=ordered_key(&seal,vertex.as_bytes(),fragment.as_deref().map(str::as_bytes),samples,depth,&[target;33][..num]);
        let key=(seal,PipelineKey{vertex,fragment,samples:samples as usize,depth:depth.map(|x|x as usize),
                targets:vec![(fmt as usize,mask&15,blend);num]});
        if let Some((last,data))=previous {
            assert_eq!(data.cmp(&bytes),last.cmp(&key),"key {i} {data:?} {bytes:?}");
        }
        previous=Some((key,bytes));
        let mut variant=BakedMetalVariant {stages:vec![],reflection:Reflection{entries:vec![]}};
        for _ in 0..next()%6 {
            let stage=stages[next() as usize%4];
            let name=names[next() as usize%names.len()].to_string();
            if next()%3!=0 {variant.stages.push(MetalStageSlots{stage,entry_wgsl:name.clone()})}
            if next()%3!=0 {variant.reflection.entries.push(ShaderEntryReflection{stage,name})}
        }
        let stage=stages[next() as usize%4];
        let name=if i%8==0 {&shader[..]} else {names[next() as usize%names.len()].as_bytes()};
        assert_eq!(stage_index(&variant,name,stage),variant.stage(name,stage).map(|v|v.library),"i={i} {name:?} {stage:?}");
        let mut keys=vec![&shader[..4],&layout[..4],&shader[1..6]];
        keys.sort();keys.dedup();
        let query=if i%4==0 {&layout[..4]} else {&shader[2..2+i%12]};
        let mut cursor=k::GmResourceProbe::default();
        loop {let row=keys.get(cursor.index as usize).map(|s|(0,*s)); if probe(&mut cursor,true,row,0,query) {break}}
        assert_eq!((cursor.token as usize).checked_sub(1),keys.binary_search(&query).err(),"i={i} {keys:?} {query:?}");
        // Each window has one registered row and one query slot.
        let mut choice=k::GmResourceChoice::default();
        let mut map=std::collections::BTreeMap::new();
        map.insert((shader,[1;32]),1);
        map.insert((shader,[2;32]),2);
        let key=(if i%5==0 {layout} else {shader},[(i%4) as u8;32]);
        let compute=i%3!=0;
        for (s,l) in map.keys() {
            let mut bytes=[0;128];
            bytes[..32].copy_from_slice(s);
            bytes[32..64].copy_from_slice(l);
            if k::gm_resources_choose(&mut choice,&mut bytes,&key.0,&key.1,compute).unwrap(){break}
        }
        let expected=map.get(&key).or_else(||if compute {map.range((key.0,[0;32])..=(key.0,[255;32])).next().map(|(_,v)|v)} else {None});
        assert_eq!(choice.token,expected.copied().unwrap_or(0),"i={i} {key:?}");
    }
    println!("{{\"resource_widths\":{n},\"archive_key_windows\":{n},\"vertex_layouts\":{n},\"stage_queries\":{n},\"archive_probes\":{n},\"library_windows\":{n},\"resource_messages\":{n}}}");
}
