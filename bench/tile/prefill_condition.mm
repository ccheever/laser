// Identical staged-SIMD conditioning before each arm's own matched warmup.
#include "decode_common.h"
extern "C" void tc_prefill_condition(const char*source_path){@autoreleasepool{
    auto d=MTLCreateSystemDefaultDevice();auto q=[d newCommandQueue];NSError*error=nil;
    auto src=[NSString stringWithContentsOfFile:@(source_path) encoding:NSUTF8StringEncoding error:&error];if(!src){fprintf(stderr,"conditioner source: %s\n",error.description.UTF8String);exit(2);}
    auto lib=library(d,src);auto p=pipeline(d,lib,@"sg_staged_gemm");
    constexpr int M=512,N=8192,K=2048;auto a=buffer(d,size_t(M)*K*2),b=buffer(d,size_t(K)*N*2),c=buffer(d,size_t(M)*N*4);
    auto fill=[](id<MTLBuffer>b){auto x=(__fp16*)b.contents;for(size_t i=0;i<b.length/2;i++)x[i]=(__fp16)((int(i%29)-14)*.03125f);};fill(a);fill(b);
    uint32_t dims[4]={M,N,K,0};NSMutableDictionary*result=[timing(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];bind(ce,@[a,b,c]);[ce setBytes:dims length:16 atIndex:3];[ce dispatchThreadgroups:MTLSizeMake(N/64,M/64,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];[ce endEncoding];})mutableCopy];
    result[@"kind"]=@"prefill_conditioning";result[@"shape"]=@[@(M),@(N),@(K)];result[@"kernel"]=@"sg_staged_gemm 64x64 BK32";emit(result);
}}
