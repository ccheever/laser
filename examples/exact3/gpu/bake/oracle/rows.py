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
    text=(src/'dxil.rs').read_text()
    constants=stmt('const DXC_VERSION:', '/// Where the Windows')+stmt('const SAMPLER_INDEX_SPACE','pub struct DxilCompiler')
    version=stmt('if !output.status.success()', ' {').replace('output.status.success()', 'ok')
    validator=stmt('if !version.contains', ' {')
    group=stmt('u8::try_from(binding.group)', '.ok_or(').replace('binding.group','group')
    dx=stmt('if shader.reflection.entries.len()', '\n    {')
    inspect=text[text.index('pub fn translate_dxil'):]
    inspect=inspect[inspect.index('if shader'):inspect.index('\n    {')]
    text=(src/'vulkan.rs').read_text()
    vk=stmt('if shader.reflection.entries.len()', '\n    {')
    compute=stmt('let compute_only', 'if !compute_only')
    (directory/'target_checks.rs').write_text(constants+'''
fn dxc(ok:bool, data:&[u8])->u32{
    let version=String::from_utf8_lossy(data);
    '''+version+''' {return 1}
    '''+validator+''' {return 2}
    0
}
fn space(group:u32)->u32{
    '''+group+'''.map(u32::from).unwrap_or(256)
}
fn target(mode:u32, shader:&Input)->u32{
    match mode {
        0=>{'''+inspect+''' {return 1}},
        1=>{'''+dx+''' {return 1}},
        _=>{'''+vk+''' {return 1}
            '''+compute+''' if compute_only{return 2}}
    }
    0
}
''')
    import re
    probe=stmt('!result.status.success()', ' {').replace('result.status.success()', 'ok').replace('result.stdout','data')
    def message(start):
        return re.search('"'+re.escape(start)+'[^"]*"',text)[0]
    formats=[message(p) for p in ['cannot run spirv-val: {err}', 'SPIR-V validator version mismatch;', 'Vulkan bake requires vertex', 'cannot run spirv-val: {e}', 'spirv-val: {e}', 'spirv-val rejected the shader:', 'cannot send SPIR-V to spirv-val:']]
    code='fn probe(ok:bool,data:&[u8])->bool{!('+probe+')}\n'
    code+='fn original(op:u32,data:&[u8])->String{let e=String::from_utf8_lossy(data);let err=&e; match op {'
    for tag,fmt in zip([1,2,3,5,6,7,8],formats):
        code+=f'{tag}=>format!({fmt}'+(',e' if tag==7 else '')+'),'
    code+='_=>unreachable!()}}'
    (directory/'validator_original.rs').write_text(code)
