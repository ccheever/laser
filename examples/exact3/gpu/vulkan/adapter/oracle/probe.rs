use ash::{vk,khr,ext};
use std::{ffi::CStr,io::Write};
struct Instance{api:u32,maintenance:bool}
include!("gv_probe.inc");
fn queue(reported:u32,ceiling:u32,queue_families:&[vk::QueueFamilyProperties])->Result<(u32,u32,u32),String>{
    let properties=vk::PhysicalDeviceProperties{api_version:reported,..Default::default()};
    let instance=Instance{api:ceiling,maintenance:false};
    include!("gv_queue.inc")
}
fn query(api:u32,extensions:u64,enable:bool)->(u64,u64){
    let instance=Instance{api,maintenance:enable};
    let has=|name:&CStr|{
        let i=[khr::dynamic_rendering::NAME,khr::synchronization2::NAME,khr::timeline_semaphore::NAME,
            ext::extended_dynamic_state::NAME,khr::maintenance5::NAME,ext::robustness2::NAME,khr::shader_float16_int8::NAME,
            khr::_16bit_storage::NAME,ext::swapchain_maintenance1::NAME].iter().position(|&n|n==name).unwrap();
        extensions&(1<<i)!=0
    };
    let maintenance3=vk::PhysicalDeviceMaintenance3Properties{max_memory_allocation_size:0x100000002,..Default::default()};
    let maintenance4=vk::PhysicalDeviceMaintenance4Properties{max_buffer_size:0x200000001,..Default::default()};
    include!("gv_chain.inc")
}
fn mask(query:vk::PhysicalDeviceFeatures2<'_>)->u64{
    let types=[vk::PhysicalDeviceDynamicRenderingFeatures::default().s_type,
        vk::PhysicalDeviceSynchronization2Features::default().s_type,
        vk::PhysicalDeviceTimelineSemaphoreFeatures::default().s_type,
        vk::PhysicalDeviceExtendedDynamicStateFeaturesEXT::default().s_type,
        vk::PhysicalDeviceMaintenance5FeaturesKHR::default().s_type,
        vk::PhysicalDeviceRobustness2FeaturesEXT::default().s_type,
        vk::PhysicalDeviceShaderFloat16Int8Features::default().s_type,
        vk::PhysicalDevice16BitStorageFeatures::default().s_type,
        vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default().s_type];
    let mut bits=0;
    let mut p=query.p_next.cast::<vk::BaseOutStructure<'_>>();
    // SAFETY: Read the common header only, while all linked feature
    // records from the original query are still in scope.
    while !p.is_null(){
        let row=unsafe{&*p};
        let bit=1<<types.iter().position(|&t|t==row.s_type).unwrap();
        assert_eq!(bits&bit,0);
        bits|=bit;
        p=row.p_next;
    }
    bits
}
fn check(f:&mut std::fs::File,mut q:Vec<u64>,want:u32,fields:&[(usize,u64)]){
    writeln!(f,"start {}",q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")).unwrap();
    let out=runtime_bridge::gv_probe_next(&mut q,0,0).unwrap();
    assert_eq!(out,want,"request mismatch {q:?}");
    assert_eq!(q[0],want as u64);
    for &(i,v) in fields{assert_eq!(q[i],v,"field {i}, {q:?}")}
    writeln!(f,"step 0|0|{want}|{}.",fields.iter().map(|(i,v)|format!("{i}={v}")).collect::<Vec<_>>().join(",")).unwrap();
}
#[test]
fn scripted_probe(){
    let mut file=std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let f=&mut file;
    for api in [4198399,4198400,4202495,4202496,4206591,4206592,u32::MAX]{
        for ceiling in [4198399,4198400,4206600]{
            for flags in [0,1,2,3,7]{
                for n in [0,1,2,3]{
                    let families:Vec<_>=[(0,3,64),(1,flags,32),(1,3,17)].into_iter().take(n)
                        .map(|(queue_count,bits,timestamp_valid_bits)|vk::QueueFamilyProperties{queue_count,queue_flags:vk::QueueFlags::from_raw(bits),timestamp_valid_bits,..Default::default()}).collect();
                    let mut q=vec![1,api as u64,ceiling as u64,n as u64,0,0,0,0];
                    for row in &families{q.extend([row.queue_count as u64,row.queue_flags.as_raw() as u64,row.timestamp_valid_bits as u64])}
                    match queue(api,ceiling,&families){
                        Ok((version,family,bits))=>check(f,q,90,&[(4,version as u64),(5,family as u64),(6,bits as u64)]),
                        Err(text) if text=="adapter API below Vulkan 1.1"=>check(f,q,91,&[]),
                        Err(text)=>{assert_eq!(text,"no graphics+compute queue");check(f,q,92,&[])}
                    }
                }
            }
        }
        for extensions in [0,1,2,4,8,16,32,64,128,256,511,0xaaaa_aaaa]{
            for on in [false,true]{
                let (chain,size)=query(api,extensions,on);
                check(f,vec![2,api as u64,extensions,on as u64,0x100000002,0x200000001,0,0,0],90,&[(6,chain),(7,size)]);
            }
        }
    }
    check(f,vec![3,0,0],94,&[]);
    for a in [0,1,2,3,4,99]{for b in [0,1,2,3,4,99]{for grants in 0..4{
        let mut q=vec![3,2,0];
        let mut choices=vec![];
        for (i,kind) in [a,b].into_iter().enumerate(){
            let physical=(1+((i+1) as u64)*0x100000000) as u64;
            let ok=(grants&(1<<i))!=0;
            choices.push((vk::PhysicalDeviceType::from_raw(kind),if ok{Ok(physical)}else{Err(format!("failure {i}"))}));
            q.extend([physical,kind as u64,ok as u64]);
        }
        match choose(choices){Ok(id)=>check(f,q,90,&[(2,id)]),Err(_)=>check(f,q,94,&[])}
    }}}
}
