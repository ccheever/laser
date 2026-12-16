use ash::{vk,khr};
use std::{ffi::{CStr,CString},sync::Mutex,io::Write};
#[path="../src/ffi/model.rs"] mod model;
mod profile_tests{
    pub const VULKAN_11_API:u32=vk::make_api_version(0,1,1,128);
    use super::vk;
    pub fn restriction()->Option<String>{None}
}
mod trace{pub fn injected(){}}
#[derive(Clone,Copy,PartialEq)] enum Path{Legacy,Core}
mod resources{
    pub struct Image{pub format:ash::vk::Format}
    pub struct Group{pub linear_sampler:bool,pub images:Vec<Image>}
}
mod convert{pub fn format(f:ash::vk::Format)->ash::vk::Format{f}}
type Diagnostics=Mutex<Vec<String>>;
include!("gv_filters.inc");

fn check(file:&mut std::fs::File,mut q:Vec<u64>,status:u32,code:i32,expected:&[(usize,u64)]){
    writeln!(file,"start {}",q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")).unwrap();
    let before=q.clone();
    assert_eq!(runtime_bridge::gv_rules_next(&mut q,status,code).unwrap(),90,"request mismatch {before:?}");
    assert_eq!(q[0],90);
    for &(k,v) in expected{assert_eq!(q[k],v,"field {k} for {before:?}")}
    writeln!(file,"step {status}|{code}|90|{}.",expected.iter().map(|(i,v)|format!("{i}={v}")).collect::<Vec<_>>().join(",")).unwrap();
}
fn limits(v:u32,a:u64,bounds:[f32;2])->vk::PhysicalDeviceLimits{
    vk::PhysicalDeviceLimits{
        max_image_dimension2_d:v,max_image_array_layers:v,max_framebuffer_width:v,max_framebuffer_height:v,
        max_color_attachments:v,max_fragment_output_attachments:v,max_vertex_input_attributes:v,max_vertex_input_bindings:v,
        max_vertex_input_attribute_offset:v,max_vertex_input_binding_stride:v,max_vertex_output_components:v,max_fragment_input_components:v,
        max_bound_descriptor_sets:v,max_per_stage_descriptor_samplers:v,max_per_stage_descriptor_uniform_buffers:v,
        max_per_stage_descriptor_storage_buffers:v,max_per_stage_descriptor_sampled_images:v,max_per_stage_resources:v,
        max_descriptor_set_samplers:v,max_descriptor_set_uniform_buffers:v,max_descriptor_set_storage_buffers:v,
        max_descriptor_set_sampled_images:v,max_uniform_buffer_range:v,max_storage_buffer_range:v,max_draw_indexed_index_value:v,
        max_viewport_dimensions:[v,v],viewport_bounds_range:bounds,min_uniform_buffer_offset_alignment:a,min_storage_buffer_offset_alignment:a,
        framebuffer_color_sample_counts:vk::SampleCountFlags::from_raw(v),framebuffer_depth_sample_counts:vk::SampleCountFlags::from_raw(v),
        sampled_image_color_sample_counts:vk::SampleCountFlags::from_raw(v),sampled_image_depth_sample_counts:vk::SampleCountFlags::from_raw(v),
        ..Default::default()
    }
}
fn fields(l:vk::PhysicalDeviceLimits)->Vec<u64>{
    let mut data=[l.max_image_dimension2_d,l.max_image_array_layers,l.max_framebuffer_width,l.max_framebuffer_height,
        l.max_color_attachments,l.max_fragment_output_attachments,l.max_vertex_input_attributes,l.max_vertex_input_bindings,
        l.max_vertex_input_attribute_offset,l.max_vertex_input_binding_stride,l.max_vertex_output_components,l.max_fragment_input_components,
        l.max_bound_descriptor_sets,l.max_per_stage_descriptor_samplers,l.max_per_stage_descriptor_uniform_buffers,
        l.max_per_stage_descriptor_storage_buffers,l.max_per_stage_descriptor_sampled_images,l.max_per_stage_resources,
        l.max_descriptor_set_samplers,l.max_descriptor_set_uniform_buffers,l.max_descriptor_set_storage_buffers,l.max_descriptor_set_sampled_images,
        l.max_uniform_buffer_range,l.max_storage_buffer_range,l.max_draw_indexed_index_value,l.max_viewport_dimensions[0],l.max_viewport_dimensions[1],
        l.viewport_bounds_range[0].to_bits(),l.viewport_bounds_range[1].to_bits()].map(u64::from).to_vec();
    data.extend([l.min_uniform_buffer_offset_alignment,l.min_storage_buffer_offset_alignment]);
    data.extend([l.framebuffer_color_sample_counts,l.framebuffer_depth_sample_counts,l.sampled_image_color_sample_counts,l.sampled_image_depth_sample_counts].map(|f|f.as_raw() as u64));
    data
}
// SAFETY: The stock model uses this same array layout of 55 VkBool32 fields.
fn features(v:[u32;55])->vk::PhysicalDeviceFeatures{unsafe{std::mem::transmute(v)}}
fn bits(v:vk::PhysicalDeviceFeatures)->[u32;55]{unsafe{std::mem::transmute(v)}}
fn enumerate(words:Vec<u64>)->Vec<(usize,u64)>{words.into_iter().enumerate().map(|(i,v)|(2+i,v)).collect()}
fn packed(op:u64,text:&str)->Vec<u64>{
    let mut q=vec![op,0,0,text.len() as u64,7];
    for chunk in text.as_bytes().chunks(8){
        let mut a=[0;8];a[..chunk.len()].copy_from_slice(chunk);q.push(u64::from_le_bytes(a));
    }
    q
}
#[test]
fn scripted_rules(){
    let mut file=std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let f=&mut file;
    for m in 0..5u64{
        let selected=model::MODELS.get(m as usize).copied();
        model::select(selected);
        for v in [0,3,4,5,11,12,13,15,16,17,24,63,64,72,96,128,255,256,257,2047,2048,4096,4097,16384,16777214,16777215,16777216,134217728,u32::MAX]{
            let bounds=match v%4{0=>[-8192.,8191.],1=>[-9000.,9000.],2=>[-3.,4.],_=>[f32::NEG_INFINITY,f32::INFINITY]};
            let l=limits(v,if v==u32::MAX{u64::MAX}else{v as u64},bounds);
            let mut q=vec![1,m];q.extend(fields(l));
            let p=model::adapter(vk::PhysicalDeviceProperties{limits:l,..Default::default()},&mut Default::default());
            check(f,q,0,0,&enumerate(fields(p.limits)));
        }
        for v in [[0;55],std::array::from_fn(|i|i as u32+1)]{
            let mut enabled=features(v);
            model::adapter(Default::default(),&mut enabled);
            let mut q=vec![2,m];q.extend(v.map(u64::from));
            check(f,q,0,0,&enumerate(bits(enabled).map(u64::from).to_vec()));
        }
        for raw in [0,9,37,43,44,50,97,98,100,103,106,109,126,127,-1]{
            for mask in [0,u32::MAX,0xaaaabbbb]{
                let fmt=vk::Format::from_raw(raw);
                let flags=vk::FormatFeatureFlags::from_raw(mask);
                let r=model::format(fmt,vk::FormatProperties{linear_tiling_features:flags,optimal_tiling_features:flags,buffer_features:flags});
                check(f,vec![3,m,raw as u32 as u64,mask as u64,mask as u64,mask as u64],0,0,
                    &[(3,r.optimal_tiling_features.as_raw() as u64),(4,r.buffer_features.as_raw() as u64),(5,r.linear_tiling_features.as_raw() as u64)]);
            }
        }
        for usage in [0,1,2,4,8,16,32,52,63]{for n in [0,256,4096,4097,u32::MAX]{
            let size=if n==0{0}else if n==256{1<<31}else{u64::MAX};
            let p=vk::ImageFormatProperties{max_extent:vk::Extent3D{width:n,height:n,depth:9},max_array_layers:n,max_resource_size:size,sample_counts:vk::SampleCountFlags::from_raw(127),max_mip_levels:7};
            let r=model::image_limits(vk::Format::D32_SFLOAT,vk::ImageUsageFlags::from_raw(usage),p);
            check(f,vec![4,m,usage as u64,127,n as u64,n as u64,n as u64,size,9],0,0,&[(3,r.sample_counts.as_raw() as u64),(4,r.max_extent.width as u64),(5,r.max_extent.height as u64),(6,r.max_array_layers as u64),(7,r.max_resource_size),(8,r.max_extent.depth as u64)]);
        }}
        for api in [0,4198400,4198528,4198529,u32::MAX]{
            let p=model::adapter(vk::PhysicalDeviceProperties{api_version:api,..Default::default()},&mut Default::default());
            for (i,name) in [khr::create_renderpass2::NAME,khr::maintenance1::NAME,khr::swapchain::NAME,khr::synchronization2::NAME,c""].into_iter().enumerate(){
                check(f,vec![5,m,api as u64,i as u64,7],0,0,&[(2,p.api_version as u64),(4,selected.is_none_or(|v|v.extension(name)) as u64)]);
            }
        }
    }
    for on in [false,true]{
        let mut matched=model::matched();matched.features=on;
        let got=bits(matched.features(features([1;55]),&features([2;55])));
        for (i,value) in got.into_iter().enumerate(){check(f,vec![6,on as u64,i as u64,1,2],0,0,&[(3,value as u64)])}
    }
    let warn="[ UNASSIGNED-BestPractices-vkCreateCommandPool-command-buffer-reset ]";
    let advisory="BestPractices-vkCreateDevice-specialuse-extension-devtools";
    let name="VK_EXT_pipeline_creation_feedback";
    for text in ["",warn,&warn[1..],&warn[..warn.len()-1],&format!("π{warn}/"),advisory,name,&format!("{name}{advisory}"),&format!("..{advisory} {name}."),&format!("{advisory}{}", &name[1..])]{
        for sev in [0,255,256,257,4096]{for kind in [0,3,4,5]{
            let message=CString::new(text).unwrap();
            let data=vk::DebugUtilsMessengerCallbackDataEXT::default().message(&message);
            let mut log=Diagnostics::default();
            // SAFETY: Both pointers and the NUL-terminated message outlive this call.
            let ret=unsafe{diagnostic(vk::DebugUtilsMessageSeverityFlagsEXT::from_raw(sev),vk::DebugUtilsMessageTypeFlagsEXT::from_raw(kind),&data,(&raw mut log).cast())};
            assert_eq!(ret,vk::FALSE);
            check(f,packed(7,text),sev,kind as i32,&[(4,log.into_inner().unwrap().len() as u64)]);
        }}
        check(f,packed(8,text),0,0,&[(4,feedback_advisory(text) as u64)]);
    }
}
