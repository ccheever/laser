include!("diagnostics.rs");
fn main(){
    let mut buf=vec![];
    let entries=entries();
    for i in 0u32..48{
        let mut src=format!("// {i}\n");
        for &(tag,from,_) in &entries{
            if tag as u32==i{src.push_str(from);src.push('\n');}
        }
        let mut out=src.repeat(2);
        let input=out.clone();
        apply_shader_faults(1u64<<i,&mut out);
        for text in [input,out]{
            buf.extend((text.len() as u32).to_le_bytes());
            buf.extend(text.as_bytes());
        }
    }
    std::fs::write("shaders.bin",buf).unwrap();
}
