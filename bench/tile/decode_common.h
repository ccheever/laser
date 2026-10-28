// @ref LLP 0010#53-what-the-meaning-covers-and-floats — TC0 clock and safe math.
#pragma once
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <map>
#include <string>
#include <vector>

static void emit(NSDictionary *row) {
    NSError *err=nil;
    NSData *data=[NSJSONSerialization dataWithJSONObject:row options:NSJSONWritingSortedKeys error:&err];
    if(!data){fprintf(stderr,"JSON: %s\n",err.description.UTF8String);exit(8);}
    puts([[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding].UTF8String);fflush(stdout);
}
static NSArray *load(){double a[3]={};getloadavg(a,3);return @[@(a[0]),@(a[1]),@(a[2])];}
static NSString *stamp(){return [[NSISO8601DateFormatter new]stringFromDate:NSDate.date];}
static id<MTLLibrary> library(id<MTLDevice>d,NSString*src){
    MTLCompileOptions *o=[MTLCompileOptions new];o.languageVersion=MTLLanguageVersion4_0;o.mathMode=MTLMathModeSafe;
    NSError*err=nil;auto l=[d newLibraryWithSource:src options:o error:&err];
    if(!l){fprintf(stderr,"Metal compile: %s\n",err.description.UTF8String);exit(2);}return l;
}
static id<MTLComputePipelineState> pipeline(id<MTLDevice>d,id<MTLLibrary>l,NSString*n,int rows=1,int unroll=1,bool indirect=false,bool split_accum=false){
    NSError*err=nil;MTLFunctionConstantValues*fc=[MTLFunctionConstantValues new];
    uint r=rows,u=unroll;[fc setConstantValue:&r type:MTLDataTypeUInt atIndex:0];[fc setConstantValue:&u type:MTLDataTypeUInt atIndex:1];
    [fc setConstantValue:&split_accum type:MTLDataTypeBool atIndex:2];
    auto fn=[l newFunctionWithName:n constantValues:fc error:&err];
    if(!fn){fprintf(stderr,"Metal function %s: %s\n",n.UTF8String,err.description.UTF8String);exit(2);}
    MTLComputePipelineDescriptor*desc=[MTLComputePipelineDescriptor new];desc.computeFunction=fn;desc.supportIndirectCommandBuffers=indirect;
    auto p=[d newComputePipelineStateWithDescriptor:desc options:MTLPipelineOptionNone reflection:nil error:&err];
    if(!p){fprintf(stderr,"Metal pipeline %s: %s\n",n.UTF8String,err.description.UTF8String);exit(2);}return p;
}
struct Span{double gpu,host;};
static Span submit(id<MTLCommandQueue>q,const std::function<void(id<MTLCommandBuffer>)>&encode){
    auto start=std::chrono::steady_clock::now();auto cb=[q commandBuffer];encode(cb);[cb commit];[cb waitUntilCompleted];
    auto stop=std::chrono::steady_clock::now();
    if(cb.status!=MTLCommandBufferStatusCompleted){fprintf(stderr,"GPU: %s\n",cb.error.description.UTF8String);exit(3);}
    double us=(cb.GPUEndTime-cb.GPUStartTime)*1e6;
    if(us<0||!std::isfinite(us)){fprintf(stderr,"Invalid GPU clock\n");exit(3);}
    return {us,std::chrono::duration<double,std::micro>(stop-start).count()};
}
static NSDictionary*measure(const std::function<Span()>&run,int logical=1){
    auto start=std::chrono::steady_clock::now();int warm=0;
    do{@autoreleasepool{run();}warm++;}while(warm<5||std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count()<.25);
    NSArray*before=load();NSMutableArray*g=[NSMutableArray new],*h=[NSMutableArray new];std::vector<double>gs,hs;
    for(int i=0;i<25;i++)@autoreleasepool{auto t=run();gs.push_back(t.gpu);hs.push_back(t.host);[g addObject:@(t.gpu)];[h addObject:@(t.host)];}
    auto sorted=gs;std::sort(sorted.begin(),sorted.end());std::sort(hs.begin(),hs.end());
    return @{ @"median_us":@(sorted[12]),@"p10_us":@(sorted[2]),@"p90_us":@(sorted[22]),@"samples_us":g,
              @"host_median_us":@(hs[12]),@"host_samples_us":h,@"logical_dispatches":@(logical),@"runs":@25,@"warmup":@(warm),
              @"warmup_min_seconds":@.25,@"load_before":before,@"load_after":load(),@"utc":stamp(),@"unofficial":@YES,
              @"clock":@"MTLCommandBuffer GPUStartTime/GPUEndTime; host encoding+commit+wait separately"};
}
static NSDictionary*timing(id<MTLCommandQueue>q,const std::function<void(id<MTLCommandBuffer>)>&encode,int n=1){
    return measure([&](){return submit(q,encode);},n);
}
static id<MTLBuffer> buffer(id<MTLDevice>d,size_t bytes,const void*data=nullptr){
    auto b=[d newBufferWithLength:bytes options:MTLResourceStorageModeShared];if(!b){fprintf(stderr,"allocation failed\n");exit(3);}
    if(data)memcpy(b.contents,data,bytes);else memset(b.contents,0,bytes);return b;
}
static void bind(id<MTLComputeCommandEncoder>ce,NSArray<id<MTLBuffer>>*buffers){
    for(NSUInteger i=0;i<buffers.count;i++)[ce setBuffer:buffers[i] offset:0 atIndex:i];
}
