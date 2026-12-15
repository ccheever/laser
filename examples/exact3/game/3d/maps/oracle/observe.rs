mod text;
use exact_game_core::data::{self, Replaced};
include!("surface.rs");
fn main() {
    page();
    let src = crate::text::shader!("lit.wgsl").to_owned();
    let mut result = src.clone();
    material_text(&mut result);
    let mut data = Vec::new();
    for text in [src.as_str(),crate::text::shader!("model.wgsl"),crate::text::shader!("model_sampling.wgsl"),result.as_str()] {
        data.extend((text.len() as u32).to_le_bytes());
        data.extend(text.as_bytes());
    }
    std::fs::write("material.bin",data).unwrap();
}

fn page(){
    use exact_gpu_device::{Command,Frame,encode};
    let mut frame=Frame{bytes:vec![1,2,3,4,5],commands:vec![Command::EndRenderPass]};
    let mut data=vec![];
    for remove in [false,true]{
        if remove{frame.commands.pop().unwrap();}
        let bytes=encode(&frame);
        data.extend((bytes.len() as u32).to_le_bytes());
        data.extend(bytes);
    }
    std::fs::write("page.bin",data).unwrap();
    use exact_gpu_device::{Handle,ShaderKey,Capabilities};
    frame.commands.push(Command::CreateBakedShaderModule(
        Handle::new(12, 9), ShaderKey([137; 32]), Capabilities(0),
    ));
    std::fs::write("native.bin",encode(&frame)).unwrap();
}
