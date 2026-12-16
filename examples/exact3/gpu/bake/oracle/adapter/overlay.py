from pathlib import Path
import os,shutil
s=Path(os.environ['S'])
root=s/'overlay'
gpu=Path(os.environ['RUST_TREE'])/'gpu'
if root.exists(): shutil.rmtree(root)
shutil.copytree(gpu,root,ignore=shutil.ignore_patterns('target','.git'))
src=root/'bake/src'
here=Path(__file__).resolve().parent
def patch(file,start,end,replacement):
    p=src/file
    t=p.read_text()
    a=t.index(start)
    b=t.index(end,a+len(start))
    p.write_text(t[:a]+replacement+'\n'+t[b:])
shutil.copyfile(here/'coordinate_one.rs',src/'coordinate_one.rs')
# The sole unsafe code is the generated binding module.
patch('lib.rs','#![forbid(unsafe_code)]','mod reflect;', '''#![deny(unsafe_code)]
#[allow(unsafe_code, unused_imports)]
mod bindings {
    include!(concat!(env!("S"), "/abi/bake.rs"));
}
use bindings::ffi;
#[allow(unsafe_code, unused_imports, dead_code)]
mod streaming {
    include!(concat!(env!("S"), "/stream/streaming.rs"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod storage {
    include!(concat!(env!("S"), "/store/libraries.rs"));
}''')
(root/'bake/build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("S").unwrap());
    println!("cargo:rustc-link-lib=static=bake");
    println!("cargo:rustc-link-search=native={}/store",std::env::var("S").unwrap());
    println!("cargo:rustc-link-lib=static=libraries");
    println!("cargo:rustc-link-search=native={}/stream",std::env::var("S").unwrap());
    println!("cargo:rustc-link-lib=static=streaming");
    println!("cargo:rerun-if-changed={}/stream/libstreaming.a",std::env::var("S").unwrap());
    println!("cargo:rerun-if-changed={}/store/liblibraries.a",std::env::var("S").unwrap());
    println!("cargo:rerun-if-changed={}/libbake.a",std::env::var("S").unwrap());
}''')
patch('rewrite.rs','fn write_manifest(', '#[cfg(test)]',(here/'publish.rs').read_text())
patch('rewrite.rs','    ranges.sort_by_key', '    Ok(())',(here/'compact.rs').read_text())
patch('compiler.rs','struct TempDir','/// What the bake','')
patch('compiler.rs','pub(crate) fn compile_in(', '#[cfg(all(test',(here/'compiler.rs').read_text())
patch('game.rs','struct Module', '/// Returns a complete', (here/'ledger.rs').read_text()+(here/'game.rs').read_text())
patch('game.rs','use std::collections::','/// The ledger','use std::collections::BTreeMap;')
patch('reflect.rs','        let key = exact_gpu_manifest::shader_text_key(wgsl);','        Ok(Self', '''        let mut digest=[0;32];
        assert!(crate::ffi::gb_key(wgsl.as_bytes(), &mut digest).unwrap());
        let key=ShaderKey(digest);''')
patch('reflect.rs','    use BindingKind::*;', 'pub fn reflect_wgsl', (here/'classify.rs').read_text()+(here/'binding.rs').read_text())
patch('reflect.rs','/// Refuses a layout','/// Validates a complete',(here/'reflect_table.rs').read_text())
patch('reflect.rs','            let (stage, workgroup_size)', '            let usage =', '''            let mut workgroup_size=ep.workgroup_size;
            let stage=match crate::ffi::gb_stage_kind(ep.stage as u32,&mut workgroup_size).unwrap(){
                0=>Stages::Vertex,1=>Stages::Fragment,3=>Stages::Compute,4=>continue,
                _=>return Err(report_text(6, &ep.name, "", ep.workgroup_size)),
            };''')
patch('reflect.rs','            bindings.sort_by_key','            entries.push','''            let keys=bindings.iter().flat_map(|b|[b.group,b.binding]).collect::<Vec<_>>();
            let bindings=ordered(0,&keys)?.into_iter().map(|i|bindings[i as usize].clone()).collect();
            let mut inputs=Vec::new();
            if stage==Stages::Vertex {
                for arg in &ep.function.arguments {
                    inputs.extend(locations(&module,&arg.binding,arg.ty).map(|p|p.0));
                }
            }
            let vertex_inputs=ordered(1,&inputs)?;''')
patch('reflect.rs','    let check = format!(', '    let module = naga::front::wgsl::parse_str(&check)', '''    let mut text = vec![0;(source.len()+256).min(u32::MAX as usize)];
    let n=crate::ffi::gb_effect(source.as_bytes(), &mut text).unwrap();
    text.truncate(n as usize);
    let check=String::from_utf8(text).unwrap();''')
# Keep Naga's own diagnostics intact. K adds bake-specific context.
for code, source in [(0, 'source'), (2, '&check')]:
    marker = f'    let module = naga::front::wgsl::parse_str({source}).map_err(|error| {{'
    patch('reflect.rs', marker, '    Ok(())', f"""    let module = naga::front::wgsl::parse_str({source})
        .map_err(|error| report_text({code}, name, &error.emit_to_string({source}), [0; 3]))?;
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|error| report_text({code+1}, name, &error.to_string(), [0; 3]))?;""")
with (src/'reflect.rs').open('a') as f:
    print((here/'messages.rs').read_text(),file=f)
patch('metal.rs','fn take_slot(', 'fn stage_slots(', '')
patch('metal.rs','    let is_vertex =', '    Ok((stage, resources))',(here/'slots.rs').read_text())
patch('metal.rs','        let stride = u32::try_from', '        let mut attributes', '''        let id=match crate::ffi::gb_mapping(i as u32,layout.stride,0).unwrap() {
            30=>return Err(slot_text(6,0)),
            31=>return Err(slot_text(7,0)),
            n=>n,
        };
        let stride=layout.stride as u32;''')
patch('metal.rs','            let offset = u32::try_from', '            let format = match', '''            if crate::ffi::gb_mapping(i as u32,layout.stride,attr.offset).unwrap()==32 {
                return Err(slot_text(8,0));
            }
            let offset=attr.offset as u32;''')
p=src/'metal.rs'
p.write_text(p.read_text().replace('id: u32::from(SIZES_BUFFER_SLOT) - 1 - i as u32,','id,'))
patch('vulkan.rs','    fn validate(&self, words:', '/// Bakes a module',(here/'validator.rs').read_text())
p=src/'vulkan.rs'
p.write_text(p.read_text().replace('.arg("--version")','.arg(validator_args(true))').replace('!result.status.success() || !result.stdout.starts_with(b"SPIRV-Tools v2025.1 ")','!crate::ffi::gb_spirv_open(result.status.success(),&result.stdout).unwrap()'))
patch('dxil.rs','fn direct_samplers(', '/// Translates one entry', '''fn direct_samplers(source:&str)->Result<String,String> {
    let mut dst=vec![0;(source.len()*2+128).min(u32::MAX as usize)];
    let result=crate::ffi::gb_samplers(source.as_bytes(),&mut dst).unwrap();
    assert!(result>>32<2);
    dst.truncate(result as u32 as usize);
    let text=String::from_utf8(dst).unwrap();
    if result>>32==0 { Ok(text) } else { Err(text) }
}''')
patch('compiler.rs','/// What the bake reads','/// Compiles each entry',(here/'route.rs').read_text())
patch('lib.rs','    compiler::compile(sources, target, math_mode).map', '\n}', '    compiler::compile_to(sources, target, math_mode, compiler::ROUTE, None)')
patch('reflect.rs','fn resolve_image_global(', 'pub(crate) fn binding_kind(', (here/'graph.rs').read_text()+'''
fn filtered_texture_globals(module: &Module,entry: &naga::Function)->Vec<u8>{
    let (offsets,words)=graph(module,entry);
    let mut live=vec![0;module.global_variables.len()];
    assert!(crate::ffi::gb_filter(&offsets,&words,&mut live).unwrap());
    live
}
''')
p=src/'reflect.rs'
p.write_text(p.read_text().replace('filtered.contains(&h)','filtered[h.index()]!=0'))
patch('rewrite.rs','    let mut handles =','        return Err("pipeline references', (here/'variants.rs').read_text())
with (src/'rewrite.rs').open('a') as f:
    print((here/'events.rs').read_text(),file=f)
    print('''
fn layout_key(layouts: &[VertexLayout]) -> [u8;32] {
    let mut bytes=Vec::new();
    crate::game::append_layouts(&mut bytes,layouts);
    let mut result=[0;32];
    assert!(crate::ffi::gb_layout(&bytes,&mut result).unwrap());
    result
}''',file=f)
# Keep imports for the unchanged test modules, drop those used only by
# the bodies removed above.
for file, replacements in {
    'compiler.rs': [('use crate::reflect::TRANSLATOR;\n',''),('MANIFEST_VERSION, MetalAbi','MetalAbi')],
    'metal.rs': [('BindingKind, ShaderEntryReflection','ShaderEntryReflection')],
    'game.rs': [('encode_metal_manifest, sha256, vertex_layouts_digest,','encode_metal_manifest,'),
                ('use std::collections::BTreeMap;', '#[cfg(test)]\nuse exact_gpu_manifest::sha256;\nuse std::collections::BTreeMap;')],
    'reflect.rs': [('Stages, VertexFormat, VertexLayout','Stages, VertexLayout'),
                   ('ImageClass, ImageDimension, Module, ScalarKind, ShaderStage','Module, ShaderStage'),
                   ('StorageAccess, StorageFormat, TypeInner','TypeInner'),
                   ('use std::collections::{BTreeMap, BTreeSet};',''),
                   ('pub(crate) const TRANSLATOR: &str = exact_gpu_manifest::SHADER_TRANSLATOR;','')],
}.items():
    p=src/file
    t=p.read_text()
    for old, new in replacements:
        assert t.count(old)==1,old
        t=t.replace(old,new)
    p.write_text(t)
patch('reflect.rs','        if let Some((_, constant))', '        let info = Validator', '''        let name = module.overrides.iter().next().and_then(|(_,c)|c.name.as_deref());
        let mut reason=vec![0;128+name.unwrap_or_default().len()];
        let n=crate::ffi::gb_override(module.overrides.len() as u32,name.is_some(),name.unwrap_or_default().as_bytes(),&mut reason).unwrap();
        if n!=0 {
            reason.truncate(n as usize);
            return Err(String::from_utf8(reason).unwrap());
        }''')
patch('metal.rs','    if shader.reflection.entries.is_empty()', '    crate::reflect::vertex_types', '''    match crate::ffi::gb_admit(shader.reflection.entries.len() as u32,shader.module.entry_points.len() as u32,layouts.len() as u32).unwrap() {
        0=>(),
        1=>return Err(slot_text(9,0)),
        _=>return Err(slot_text(10,0)),
    }''')
patch('metal.rs','    for (i, entry) in entries','        let (stage, resources)', '''    let mut held=vec![0;entries.len()];
    let count=crate::ffi::gb_hold(&entry_packet(entries,layouts),&mut held).unwrap();
    for &id in &held[..count as usize] {
        let i=id as usize;
        let entry=&entries[i];''')
with (src/'metal.rs').open('a') as f:
    print((here/'entries.rs').read_text(),file=f)
patch('dxil.rs','        let version = String::from_utf8_lossy', '            return Err(format!(', '''        let code=crate::ffi::gb_dxc_open(output.status.success(), &output.stdout).unwrap();
        if code==1 {
            let version=String::from_utf8_lossy(&output.stdout);''')
patch('dxil.rs','        if !version.contains(DXIL_VERSION)', '            return Err(', '        if code==2 {')
patch('dxil.rs','        let space = u8::try_from', '        // The translator', '''        let space=u8::try_from(crate::ffi::gb_dxc_space(binding.group).unwrap())
            .map_err(|_| "DXIL bind group above 253; fix: use lower group numbers")?;''')
for mode,start in enumerate(['    if shader\n        .reflection','    if shader.reflection.entries.len()']):
    patch('dxil.rs',start,'        return Err(',f'''    let stages=shader.reflection.entries.iter().map(|e|e.stage as u8).collect::<Vec<_>>();
    if crate::ffi::gb_target({mode},shader.module.entry_points.len() as u32,&stages).unwrap()!=0 {{''')
def layout_set(file,artifact):
    patch(file,'    let mut artifact = '+artifact, '        manifest_sha256:', '''
    let mut hashes=Vec::new();
    for layout in layouts {
        let mut data=Vec::new();
        crate::game::append_layouts(&mut data,layout);
        let mut hash=[0;32];
        assert!(crate::ffi::gb_layout(&data,&mut hash).unwrap());
        hashes.push(hash);
    }
    let mut order=vec![0;hashes.len()];
    let n=crate::ffi::gb_key_order(hashes.as_flattened(),32,true,&mut order).unwrap();
    let mut artifact = '''+artifact+''' {
        reflection: shader.reflection,
        vertex_layouts: order[..n as usize].iter().map(|&i|hashes[i as usize]).collect(),''')
layout_set('dxil.rs','BakedDxilShader')
layout_set('vulkan.rs','BakedVulkanShader')
patch('vulkan.rs','    if shader.reflection.entries.len()', '    let restrict =', '''    let stages=shader.reflection.entries.iter().map(|e|e.stage as u8).collect::<Vec<_>>();
    match crate::ffi::gb_target(2,shader.module.entry_points.len() as u32,&stages).unwrap() {
        0=>vertex_types(&shader.module, layouts)?,
        2=>(),
        _=>return Err(validator_error(3,&[])),
    }''')
patch('vulkan.rs','            .map_err(|err| {', '        Ok(Self(path.into()))','''            .map_err(|err| validator_error(1,err.to_string().as_bytes()))?;
        if !crate::ffi::gb_spirv_open(result.status.success(),&result.stdout).unwrap() {
            return Err(validator_error(2,&[]));
        }''')
patch('metal.rs','        let selected = match stage.stage', '            ..Default::default()', '''        let flags=crate::ffi::gb_pipeline(stage.stage as u32,mappings.len() as u32).unwrap();
        let selected=match flags&255 {
            0=>naga::ShaderStage::Vertex,
            3=>naga::ShaderStage::Fragment,
            4=>naga::ShaderStage::Compute,
            _=>return Err(slot_text(5,0)),
        };
        let pulling=flags&256!=0;
        let pipeline=msl::PipelineOptions{
            entry_point:Some((selected,stage.entry_wgsl.clone())),
            vertex_pulling_transform:pulling,
            vertex_buffer_mappings:if pulling {mappings.clone()} else {Vec::new()},''')
with (src/'metal.rs').open('a') as f:
    print('''
fn slot_text(code:u32,n:u32)->String {
    let mut dst=[0;128];
    let end=crate::ffi::gb_slot_text(code,n,&mut dst).unwrap();
    String::from_utf8(dst[..end as usize].to_vec()).unwrap()
}''',file=f)
p=src/'metal.rs'
p.write_text(p.read_text().replace('ShaderReflection, Stages, VertexFormat','ShaderReflection, VertexFormat'))
p=src/'vulkan.rs'
p.write_text(p.read_text().replace('    collections::BTreeSet,\n','').replace(
    'use exact_gpu_manifest::{vertex_layouts_digest, vulkan::BakedVulkanShader};',
    '#[cfg(test)]\nuse exact_gpu_manifest::vertex_layouts_digest;\nuse exact_gpu_manifest::vulkan::BakedVulkanShader;'))
patch('rewrite.rs','    let mut sources = BTreeMap::new();','    let mut rewritten', '    let mut sources=Vec::new();')
patch('rewrite.rs','                sources.entry(key)', '                *cmd =', '''                sources.push(Some(SourceShaderEntry{key,wgsl:wgsl.into(),reflection}));''')
patch('rewrite.rs','    Ok((rewritten, sources.into_values()', '/// Copy the union', '''    let keys=sources.iter().flat_map(|s|s.as_ref().unwrap().key.0).collect::<Vec<_>>();
    let mut indices=vec![0;sources.len()];
    let n=crate::ffi::gb_key_order(&keys,32,true,&mut indices).unwrap();
    let sources=indices[..n as usize].iter().map(|&i|sources[i as usize].take().unwrap()).collect();
    Ok((rewritten,sources))
}
''')
patch('rewrite.rs','    for (key, digest, stage, name) in requested', '    Ok(RewrittenRecording', (here/'required.rs').read_text())
p=src/'rewrite.rs'
p.write_text(p.read_text().replace('    collections::BTreeMap,\n',''))
for original,width,keys in [
    ('entries.sort_by_key(|e| (e.key, e.vertex_layouts_hash));',64,'[e.key.0,e.vertex_layouts_hash].concat()'),
    ('entries.sort_by_key(|e| e.reflection.key);',32,'e.reflection.key.0'),
]:
    p=src/'game.rs'
    t=p.read_text()
    assert original in t
    p.write_text(t.replace(original,f'''let keys=entries.iter().flat_map(|e|{keys}).collect::<Vec<_>>();
            let mut ids=vec![0;entries.len()];
            assert_eq!(crate::ffi::gb_key_order(&keys,{width},false,&mut ids).unwrap() as usize,entries.len());
            let mut slots=entries.drain(..).map(Some).collect::<Vec<_>>();
            let entries=ids.into_iter().map(|i|slots[i as usize].take().unwrap()).collect::<Vec<_>>();'''))

# Use the sibling's unmodified K backend and typed argument conversions
# for real Cargo execution. The independent Rust oracle stays untouched.
import subprocess
integrated=s/'integrated'
if integrated.exists(): shutil.rmtree(integrated)
subprocess.run(['python3','oracle/adapter/overlay.py','integrated'],cwd='vendor/manifest',
               env=dict(os.environ,R=str(gpu)),check=True)
shutil.copytree(integrated/'manifest/src',root/'manifest/src',dirs_exist_ok=True)
(root/'manifest/build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("S"));
    println!("cargo:rerun-if-changed={}/libgm.a",env!("S"));
}''')
p=src/'lib.rs'
p.write_text(p.read_text().replace('use bindings::ffi;', 'pub use bindings::ffi;'))
p=root/'bake/examples/bake_vulkan_reading.rs'
text=p.read_text()
p.write_text(text[:text.index('    let write =')].replace('    collections::BTreeMap,\n','')+(here/'reading.rs').read_text())
