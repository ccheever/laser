// Included by the host harness to keep inventory and performance paths separate.
static void mpp_inventory(id<MTLDevice>d,id<MTLCommandQueue>q) {
    for(NSString *at in @[@"half",@"float",@"bfloat"]) for(NSString *bt in @[@"half",@"float",@"bfloat"]) {
        NSString *src=[NSString stringWithFormat:@"#include <metal_stdlib>\n#include <metal_tensor>\n#include <MetalPerformancePrimitives/MetalPerformancePrimitives.h>\nusing namespace metal;using namespace mpp::tensor_ops;\nkernel void probe(device float*out [[buffer(0)]],uint t [[thread_index_in_threadgroup]]){threadgroup %@ a[1024];threadgroup %@ b[1024];for(uint i=t;i<1024;i+=128){a[i]=%@(int(i%%7)-3)*%@(0.25);b[i]=%@(int(i%%5)-2)*%@(0.5);}threadgroup_barrier(mem_flags::mem_threadgroup);tensor<threadgroup %@,extents<int,32,32>,tensor_inline>A(a,extents<int,32,32>());tensor<threadgroup %@,extents<int,32,32>,tensor_inline>B(b,extents<int,32,32>());tensor<device float,extents<int,32,32>,tensor_inline>C(out,extents<int,32,32>());constexpr auto desc=matmul2d_descriptor(32,32,32,false,false,false);matmul2d<desc,execution_simdgroups<4>> op;auto cc=op.get_destination_cooperative_tensor<decltype(A),decltype(B),float>();op.run(A,B,cc);cc.store(C);}",at,bt,at,at,bt,bt,at,bt];
        NSError*e=nil;auto l=library(d,src,&e);
        if(!l){emit(@{@"kind":@"MPP_probe",@"a":at,@"b":bt,@"acc":@"float",@"compiled":@NO,@"error":e.description});continue;}
        auto p=pipeline(d,l,@"probe");auto out=[d newBufferWithLength:4096 options:MTLResourceStorageModeShared];
        double t=submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce setBuffer:out offset:0 atIndex:0];[ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];[ce endEncoding];});
        float*o=(float*)out.contents;double maxerr=0;
        for(int r=0;r<32;r++)for(int c=0;c<32;c++){float ref=0;for(int k=0;k<32;k++)ref+=((r*32+k)%7-3)*.25f*((k*32+c)%5-2)*.5f;maxerr=std::max(maxerr,double(fabs(o[r*32+c]-ref)));}
        emit(@{@"kind":@"MPP_probe",@"a":at,@"b":bt,@"acc":@"float",@"tile":@[@32,@32,@32],@"scope_simdgroups":@4,@"compiled":@YES,@"ran":@YES,@"max_abs_error":@(maxerr),@"gpu_us":@(t*1e6),@"pipeline_static_threadgroup_bytes":@(p.staticThreadgroupMemoryLength)});
        if(maxerr!=0)exit(4);
    }
}
