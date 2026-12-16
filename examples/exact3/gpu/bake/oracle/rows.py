from pathlib import Path

def extract(src, directory):
    text=(src/'reflect.rs').read_text()
    def stmt(a,b):
        return text[text.index(a):text.index(b,text.index(a))]
    # Preserve the Rust blocks. Only adapt their surrounding data and result carriers.
    stage=stmt('let (stage, workgroup_size) = match','let usage = info')
    stage=stage[:stage.index('return Err(')]+'return (5,dims);\n                    }\n'+stage[stage.index('(Stages::Compute, ep.workgroup_size)'):]
    stage=stage.replace('_ => continue','_ => return (4,[0;3])').replace('ep.workgroup_size','dims').replace('ep.stage','stage')
    (directory/'rust_rows.rs').write_text('''
fn original_binding_order(v:&[(u32,u32)])->Vec<u32>{
    struct Pair {group:u32,binding:u32,id:u32}
    let mut bindings=v.iter().enumerate().map(|(i,&(group,binding))|Pair{group,binding,id:i as u32}).collect::<Vec<_>>();
    '''+stmt('bindings.sort_by_key','let mut vertex_inputs')+'''
    bindings.iter().map(|p|p.id).collect()
}
fn original_input_set(mut vertex_inputs:Vec<u32>)->Vec<u32>{
    '''+stmt('vertex_inputs.sort_unstable();','\n            }')+'''
    vertex_inputs
}
fn original_stage(t:u32,dims:[u32;3])->(u32,[u32;3]){
    use exact_gpu_device::Stages;
    use naga::ShaderStage;
    let stage=match t {0=>ShaderStage::Vertex,3=>ShaderStage::Fragment,4=>ShaderStage::Compute,_=>ShaderStage::Task};
    '''+stage+'''
    (stage as u32,workgroup_size)
}''')
