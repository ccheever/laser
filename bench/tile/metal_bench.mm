// @ref LLP 0010#53-what-the-meaning-covers-and-floats — declared device envelope.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <MetalPerformanceShaders/MetalPerformanceShaders.h>
#import <Accelerate/Accelerate.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <string>
#include <vector>
#include <sys/time.h>
#include <dlfcn.h>
#include <chrono>

static void emit(NSDictionary *row) {
    NSData *data=[NSJSONSerialization dataWithJSONObject:row options:NSJSONWritingSortedKeys error:nil];
    puts([[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding].UTF8String); fflush(stdout);
}
static NSArray *load() { double a[3]; getloadavg(a,3); return @[@(a[0]),@(a[1]),@(a[2])]; }
static NSString *stamp() { return [[NSISO8601DateFormatter new] stringFromDate:NSDate.date]; }
static id<MTLLibrary> library(id<MTLDevice> d, NSString *src, NSError **err) {
    MTLCompileOptions *o=[MTLCompileOptions new];
    o.languageVersion=MTLLanguageVersion4_0; o.mathMode=MTLMathModeSafe;
    return [d newLibraryWithSource:src options:o error:err];
}
static id<MTLComputePipelineState> pipeline(id<MTLDevice>d,id<MTLLibrary>l,NSString*n) {
    NSError *e=nil; auto p=[d newComputePipelineStateWithFunction:[l newFunctionWithName:n] error:&e];
    if(!p) { fprintf(stderr,"pipeline %s: %s\n",n.UTF8String,e.description.UTF8String); exit(2); } return p;
}
static double submit(id<MTLCommandQueue>q,std::function<void(id<MTLCommandBuffer>)> encode) {
    auto cb=[q commandBuffer]; encode(cb); [cb commit]; [cb waitUntilCompleted];
    if(cb.status!=MTLCommandBufferStatusCompleted) {fprintf(stderr,"GPU error %s\n",cb.error.description.UTF8String);exit(3);}
    double t=cb.GPUEndTime-cb.GPUStartTime;
    if(!(t>0)) {fprintf(stderr,"invalid GPU timestamps\n");exit(3);} return t;
}
static NSDictionary *timing(id<MTLCommandQueue>q,std::function<void(id<MTLCommandBuffer>)>encode,int reps=1) {
    auto warm_start=std::chrono::steady_clock::now();int warm_runs=0;
    do {@autoreleasepool{submit(q,encode);}warm_runs++;}
    while(warm_runs<5||std::chrono::duration<double>(std::chrono::steady_clock::now()-warm_start).count()<0.25);
    NSArray *before=load(); std::vector<double>ts;
    for(int i=0;i<25;i++) @autoreleasepool {ts.push_back(submit(q,encode)/reps);}
    std::vector<double>sorted=ts;std::sort(sorted.begin(),sorted.end());
    NSMutableArray *raw=[NSMutableArray new]; for(double t:ts)[raw addObject:@(t*1e6)];
    return @{ @"median_us":@(sorted[12]*1e6),@"min_us":@(sorted[0]*1e6),@"max_us":@(sorted[24]*1e6),
              @"samples_us":raw,@"runs":@25,@"warmup":@(warm_runs),@"warmup_min_seconds":@0.25,@"dispatches_per_sample":@(reps),
              @"load_before":before,@"load_after":load(),@"utc":stamp(),@"clock":@"MTLCommandBuffer GPUStartTime/GPUEndTime",@"unofficial":@YES};
}
static void inventory(id<MTLDevice>d,id<MTLCommandQueue>q) {
    emit(@{@"kind":@"device",@"name":d.name,@"max_threadgroup_memory":@(d.maxThreadgroupMemoryLength),
           @"max_threads":@[@(d.maxThreadsPerThreadgroup.width),@(d.maxThreadsPerThreadgroup.height),@(d.maxThreadsPerThreadgroup.depth)],
           @"unified_memory":@(d.hasUnifiedMemory),@"recommended_working_set":@(d.recommendedMaxWorkingSetSize),
           @"max_buffer_length":@(d.maxBufferLength),@"load":load(),@"utc":stamp()});
    auto out=[d newBufferWithLength:16384 options:MTLResourceStorageModeShared];
    for(NSString *at in @[@"half",@"float",@"bfloat"]) for(NSString *bt in @[@"half",@"float",@"bfloat"]) {
        NSString *src=[NSString stringWithFormat:@"#include <metal_stdlib>\n#include <metal_simdgroup_matrix>\nusing namespace metal;\nkernel void probe(device float *out [[buffer(0)]], uint t [[thread_index_in_threadgroup]], uint sw [[threads_per_simdgroup]]) {threadgroup %@ a[64];threadgroup %@ b[64];for(uint i=t;i<64;i+=32){a[i]=%@(int(i%%7)-3)*%@(0.25); b[i]=%@(int(i%%5)-2)*%@(0.5);} threadgroup_barrier(mem_flags::mem_threadgroup);simdgroup_matrix<%@,8,8> A;simdgroup_matrix<%@,8,8>B;auto C=make_filled_simdgroup_matrix<float,8>(0); simdgroup_load(A,a,8);simdgroup_load(B,b,8);simdgroup_multiply_accumulate(C,A,B,C);simdgroup_store(C,out,8);if(t==0)out[64]=sw;}",at,bt,at,at,bt,bt,at,bt];
        NSError*e=nil;auto l=library(d,src,&e);
        if(!l){emit(@{@"kind":@"simdgroup",@"a":at,@"b":bt,@"acc":@"float",@"compiled":@NO,@"error":e.description});continue;}
        auto p=pipeline(d,l,@"probe");
        double t=submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce setBuffer:out offset:0 atIndex:0];[ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(32,1,1)];[ce endEncoding];});
        float*o=(float*)out.contents;double maxerr=0;
        for(int r=0;r<8;r++)for(int c=0;c<8;c++){float ref=0;for(int k=0;k<8;k++)ref+=((r*8+k)%7-3)*.25f*((k*8+c)%5-2)*.5f;maxerr=std::max(maxerr,double(fabs(o[r*8+c]-ref)));}
        emit(@{@"kind":@"simdgroup",@"a":at,@"b":bt,@"acc":@"float",@"compiled":@YES,@"ran":@YES,@"max_abs_error":@(maxerr),@"simd_width_kernel":@(o[64]),@"simd_width_pipeline":@(p.threadExecutionWidth),@"gpu_us":@(t*1e6)});
        if(maxerr!=0)exit(4);
    }
    for(int size:{4,16}) {
        NSString*src=[NSString stringWithFormat:@"#include <metal_stdlib>\n#include <metal_simdgroup_matrix>\nusing namespace metal; kernel void p(device float *out){auto x=make_filled_simdgroup_matrix<float,%d>(0);simdgroup_store(x,out);}",size];
        NSError*e=nil; auto l=library(d,src,&e);
        emit(@{@"kind":@"negative_size",@"size":@(size),@"compiled":@(l!=nil),@"error":e?e.description:@"unexpected support"});
    }
    NSString*src=@"#include <metal_stdlib>\nusing namespace metal;kernel void p(device uint*out [[buffer(0)]],threadgroup uint*s [[threadgroup(0)]],constant uint &n [[buffer(1)]],uint t [[thread_index_in_threadgroup]],uint nt [[threads_per_threadgroup]],uint sw [[threads_per_simdgroup]]){for(uint i=t;i<n;i+=nt)s[i]=i^0x55aa;threadgroup_barrier(mem_flags::mem_threadgroup);for(uint i=t;i<n;i+=nt)out[i]=s[n-1-i];if(t==0){out[n]=nt;out[n+1]=sw;}}";
    NSError*e=nil;auto l=library(d,src,&e);auto p=pipeline(d,l,@"p");
    uint n=uint(d.maxThreadgroupMemoryLength/4), threads=uint(std::min(NSUInteger(1024),p.maxTotalThreadsPerThreadgroup));
    auto big=[d newBufferWithLength:(n+2)*4 options:MTLResourceStorageModeShared];
    double t=submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce setBuffer:big offset:0 atIndex:0];[ce setBytes:&n length:4 atIndex:1];[ce setThreadgroupMemoryLength:n*4 atIndex:0];[ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(threads,1,1)];[ce endEncoding];});
    uint *v=(uint*)big.contents;bool ok=true;for(uint i=0;i<n;i++)ok&=(v[i]==((n-1-i)^0x55aa));
    emit(@{@"kind":@"threadgroup_probe",@"bytes_ran":@(n*4),@"threads_ran":@(v[n]),@"simd_width":@(v[n+1]),@"pipeline_max_threads":@(p.maxTotalThreadsPerThreadgroup),@"correct":@(ok),@"gpu_us":@(t*1e6)});if(!ok)exit(4);
}
#include "mpp_probe.inc"
static void copy_bench(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,bool large=false) {
    auto p=pipeline(d,l,@"stream_copy");
    auto sizes=large?std::vector<size_t>{size_t(4)<<30}:std::vector<size_t>{size_t(64)<<20,size_t(256)<<20,size_t(1024)<<20};
    for(size_t bytes:sizes) @autoreleasepool {
        auto a=[d newBufferWithLength:bytes options:MTLResourceStorageModeShared];auto b=[d newBufferWithLength:bytes options:MTLResourceStorageModeShared];
        uint32_t *x=(uint32_t*)a.contents;for(size_t i=0;i<bytes/4;i++)x[i]=uint32_t(i*2654435761u);
        memset(b.contents,0,bytes);
        auto encode=[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce setBuffer:a offset:0 atIndex:0];[ce setBuffer:b offset:0 atIndex:1];[ce dispatchThreads:MTLSizeMake(bytes/16,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];[ce endEncoding];};
        NSMutableDictionary*r=[timing(q,encode) mutableCopy];bool ok=memcmp(a.contents,b.contents,bytes)==0;
        r[@"kind"]=@"copy";r[@"buffer_bytes"]=@(bytes);r[@"bytes"]=@(2*bytes);r[@"GB_s"]=@(2.0*bytes/[r[@"median_us"] doubleValue]/1000);r[@"correct"]=@(ok);emit(r);if(!ok)exit(4);
    }
}
static void timestamp_check(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l) {
    void*handle=dlopen("bench/tile/.build/metal-timestamps.dylib",RTLD_NOW);if(!handle)exit(6);
    auto install=(void*(*)())dlsym(handle,"tc_install");
    auto clsname=(const char*(*)(void*))dlsym(handle,"tc_class");
    auto uninstall=(void(*)(void*))dlsym(handle,"tc_uninstall");
    auto begin=(void(*)(void*))dlsym(handle,"tc_begin");auto end=(int(*)(void*,double*))dlsym(handle,"tc_end");
    void*context=install();NSString*cls=@(clsname(context));auto p=pipeline(d,l,@"stream_copy");
    auto a=[d newBufferWithLength:16384 options:MTLResourceStorageModeShared];auto b=[d newBufferWithLength:16384 options:MTLResourceStorageModeShared];
    for(int i=0;i<5;i++) {
        begin(context);double direct=submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce setBuffer:a offset:0 atIndex:0];[ce setBuffer:b offset:0 atIndex:1];[ce dispatchThreads:MTLSizeMake(1024,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];[ce endEncoding];});
        double values[2];int count=end(context,values);
        emit(@{@"kind":@"timestamp_hook_check",@"class":cls,@"command_buffers":@(count),@"direct_us":@(direct*1e6),@"hook_sum_us":@(values[0]*1e6),@"hook_span_us":@(values[1]*1e6),@"equal":@(count==1&&direct==values[0]&&direct==values[1])});
        if(count!=1||direct!=values[0]||direct!=values[1])exit(6);
    }
    uninstall(context);dlclose(handle);
}
static NSDictionary*validate(id<MTLBuffer>a,id<MTLBuffer>b,id<MTLBuffer>c,int M,int N,int K) {
    auto x=(__fp16*)a.contents,y=(__fp16*)b.contents;auto out=(float*)c.contents;
    std::vector<float>af(M*K),bf(K*N),ref(M*N);
    for(int i=0;i<M*K;i++)af[i]=x[i];for(int i=0;i<K*N;i++)bf[i]=y[i];
    cblas_sgemm(CblasRowMajor,CblasNoTrans,CblasNoTrans,M,N,K,1,af.data(),K,bf.data(),N,0,ref.data(),N);
    double maxerr=0,rms=0;int fail=0;
    for(int i=0;i<M*N;i++){double e=fabs(out[i]-ref[i]);if(!std::isfinite(out[i])||e>0.002+0.0002*fabs(ref[i]))fail++;maxerr=std::max(maxerr,e);rms+=e*e;}
    double serialerr=0;int serialfail=0;
    for(int j=0;j<1024;j++){int r=(j*113+7)%M,col=(j*197+3)%N;float s=0;for(int k=0;k<K;k++)s=std::fma(af[r*K+k],bf[k*N+col],s);double e=fabs(out[r*N+col]-s);serialerr=std::max(serialerr,e);if(!std::isfinite(out[r*N+col])||e>0.002+0.0002*fabs(s))serialfail++;}
    return @{@"observed_first_output":@(out[0]),@"first_reference":@(ref[0]),@"full_reference":@"Accelerate SGEMM fp32",@"checked_elements":@(M*N),@"max_abs_error":@(maxerr),@"rms_error":@(sqrt(rms/(M*N))),@"failures":@(fail),@"serial_reference":@"1024 coordinates; ascending K fp32 std::fma",@"serial_max_abs_error":@(serialerr),@"serial_failures":@(serialfail),@"envelope":@"abs(error) <= 0.002 + 0.0002*abs(reference)"};
}
static void gemm(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,int M=512,bool calibration=false,bool accuracy=false) {
    auto shapes=accuracy?std::vector<std::pair<int,int>>{{64,2048}}:calibration?std::vector<std::pair<int,int>>{{4096,4096}}:std::vector<std::pair<int,int>>{{2048,2048},{512,2048},{8192,2048},{2048,8192}};
    for(auto dims:shapes) @autoreleasepool {
        int N=dims.first,K=dims.second;
        auto a=[d newBufferWithLength:M*K*2 options:MTLResourceStorageModeShared];
        auto b=[d newBufferWithLength:K*N*2 options:MTLResourceStorageModeShared];
        auto c=[d newBufferWithLength:M*N*4 options:MTLResourceStorageModeShared];
        uint32_t rng=0x12345678;auto randval=[&](){rng^=rng<<13;rng^=rng>>17;rng^=rng<<5;return (__fp16)((int(rng&65535)-32768)/65536.0f);};
        for(int i=0;i<M*K;i++)((__fp16*)a.contents)[i]=randval();for(int i=0;i<K*N;i++)((__fp16*)b.contents)[i]=randval();
        if(accuracy){
            for(int i=0;i<M*K;i++)((__fp16*)a.contents)[i]=1;
            for(int k=0;k<K;k++)for(int n=0;n<N;n++)((__fp16*)b.contents)[k*N+n]=k==0?2048:(k==K-1?-2048:0.125f);
        }
        auto ad=[MPSMatrixDescriptor matrixDescriptorWithRows:M columns:K rowBytes:K*2 dataType:MPSDataTypeFloat16];
        auto bd=[MPSMatrixDescriptor matrixDescriptorWithRows:K columns:N rowBytes:N*2 dataType:MPSDataTypeFloat16];
        auto cd=[MPSMatrixDescriptor matrixDescriptorWithRows:M columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
        auto ma=[[MPSMatrix alloc]initWithBuffer:a descriptor:ad],mb=[[MPSMatrix alloc]initWithBuffer:b descriptor:bd],mc=[[MPSMatrix alloc]initWithBuffer:c descriptor:cd];
        auto mps=[[MPSMatrixMultiplication alloc]initWithDevice:d transposeLeft:NO transposeRight:NO resultRows:M resultColumns:N interiorColumns:K alpha:1 beta:0];
        for(NSString*arm in @[@"MPS",@"simdgroup",@"simdgroup-staged",@"MPP"]) {
            id<MTLComputePipelineState>p=nil;if(![arm isEqual:@"MPS"])p=pipeline(d,l,[arm isEqual:@"MPP"]?@"mpp_gemm":([arm isEqual:@"simdgroup-staged"]?@"sg_staged_gemm":@"sg_gemm"));
            std::function<void(id<MTLCommandBuffer>)> encode=[&](id<MTLCommandBuffer>cb){
                if([arm isEqual:@"MPS"]){[mps encodeToCommandBuffer:cb leftMatrix:ma rightMatrix:mb resultMatrix:mc];return;}
                auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce setBuffer:a offset:0 atIndex:0];[ce setBuffer:b offset:0 atIndex:1];[ce setBuffer:c offset:0 atIndex:2];
                uint32_t ds[4]={uint32_t(M),uint32_t(N),uint32_t(K),0};[ce setBytes:ds length:16 atIndex:3];int tile=[arm isEqual:@"simdgroup"]?32:64;
                [ce dispatchThreadgroups:MTLSizeMake(N/tile,M/tile,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];[ce endEncoding];};
            memset(c.contents,0xff,M*N*4);
            NSMutableDictionary*r=[timing(q,encode) mutableCopy];auto val=validate(a,b,c,M,N,K);
            r[@"kind"]=accuracy?@"accumulation_probe":calibration?@"gemm_calibration":@"gemm";r[@"arm"]=arm;r[@"M"]=@(M);r[@"N"]=@(N);r[@"K"]=@(K);r[@"FLOPs"]=@(2ll*M*N*K);r[@"bytes"]=@(2ll*M*K+2ll*K*N+4ll*M*N);r[@"TFLOP_s"]=@(2.0*M*N*K/[r[@"median_us"] doubleValue]/1e6);r[@"validation"]=val;
            if(p){r[@"pipeline_static_threadgroup_bytes"]=@(p.staticThreadgroupMemoryLength);r[@"pipeline_max_threads"]=@(p.maxTotalThreadsPerThreadgroup);}
            emit(r);if([val[@"failures"]intValue]||[val[@"serial_failures"]intValue])exit(4);
        }
    }
}
int main(int argc,const char**argv) {@autoreleasepool{
    auto d=MTLCreateSystemDefaultDevice();if(!d){fprintf(stderr,"No Metal device\n");return 1;}auto q=[d newCommandQueue];
    NSString*mode=argc>1?@(argv[1]):@"all";
    if([mode isEqual:@"inventory"]||[mode isEqual:@"all"])inventory(d,q);
    if([mode isEqual:@"inventory"])return 0;
    if([mode isEqual:@"mpp-inventory"]){mpp_inventory(d,q);return 0;}
    NSError*e=nil;NSString*src=[NSString stringWithContentsOfFile:@"bench/tile/kernels.metal" encoding:NSUTF8StringEncoding error:&e];
    auto l=library(d,src,&e);if(!l){fprintf(stderr,"library: %s\n",e.description.UTF8String);return 2;}
    if([mode isEqual:@"hook-check"]){timestamp_check(d,q,l);return 0;}
    if([mode isEqual:@"copy"]||[mode isEqual:@"all"])copy_bench(d,q,l);
    if([mode isEqual:@"bandwidth-check"])copy_bench(d,q,l,true);
    if([mode isEqual:@"gemm"]||[mode isEqual:@"all"])gemm(d,q,l);
    if([mode isEqual:@"calibration"])gemm(d,q,l,4096,true);
    if([mode isEqual:@"accuracy"])gemm(d,q,l,64,false,true);
}}
