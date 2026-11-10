// Trusted host implementation of the checked plan. No model-specific dispatches.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <vector>
#include <dlfcn.h>
#include <cstdlib>
static int fail(NSString*s){fprintf(stderr,"%s\n",s.UTF8String);return 1;}
static void json(NSDictionary*d){NSError*e=nil;NSData*b=[NSJSONSerialization dataWithJSONObject:d options:NSJSONWritingSortedKeys error:&e];if(!b){fail(e.description);exit(1);}puts([[NSString alloc]initWithData:b encoding:NSUTF8StringEncoding].UTF8String);}
static NSArray*load(){double a[3];getloadavg(a,3);return @[@(a[0]),@(a[1]),@(a[2])];}
int main(int argc,char**argv){@autoreleasepool{
    if(argc!=3)return fail(@"usage: layer-driver plan.json validate|benchmark");
    NSError*error=nil;NSData*data=[NSData dataWithContentsOfFile:@(argv[1]) options:0 error:&error];
    if(!data)return fail(error.description);
    NSArray*paths=[NSJSONSerialization JSONObjectWithData:data options:0 error:&error];NSMutableArray*plans=[NSMutableArray new];for(NSString*path in paths){auto image=[NSData dataWithContentsOfFile:path];[plans addObject:[NSJSONSerialization JSONObjectWithData:image options:0 error:&error]];}NSDictionary*plan=plans[0];
    if(!plan||[plan[@"command_buffers"]intValue]!=1)return fail(@"invalid plan");
    NSArray*decls=plan[@"buffers"],*stages=plan[@"stages"];
    id<MTLDevice>device=MTLCreateSystemDefaultDevice();if(!device)return fail(@"no Metal device");
    NSMutableArray*sets=[NSMutableArray new];for(NSDictionary*bankPlan in plans){NSMutableArray<id<MTLBuffer>>*buffers=[NSMutableArray new];
for(NSDictionary*d in bankPlan[@"buffers"]){
        auto bytes=[d[@"bytes"]unsignedLongLongValue];auto image=[NSData dataWithContentsOfFile:d[@"path"] options:0 error:&error];
        if(!image||!bytes||bytes!=image.length||bytes>device.maxBufferLength)return fail(@"exact allocation length mismatch");
        auto b=[device newBufferWithBytes:image.bytes length:bytes options:MTLResourceStorageModeShared];if(!b)return fail(@"allocation failed");[buffers addObject:b];
    }
    [sets addObject:buffers];}
NSMutableArray<id<MTLBuffer>>*buffers=sets[0];
    MTLCompileOptions*options=[MTLCompileOptions new];options.languageVersion=MTLLanguageVersion4_0;options.mathMode=MTLMathModeSafe;options.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
    NSMutableArray<id<MTLComputePipelineState>>*pipelines=[NSMutableArray new];
    for(NSDictionary*s in stages){
        auto source=[NSString stringWithContentsOfFile:s[@"source"] encoding:NSUTF8StringEncoding error:&error];if(!source)return fail(error.description);
        auto lib=[device newLibraryWithSource:source options:options error:&error];if(!lib)return fail(error.description);
        auto fn=[lib newFunctionWithName:s[@"entry"]];if(!fn)return fail(@"missing entry");auto p=[device newComputePipelineStateWithFunction:fn error:&error];if(!p)return fail(error.description);
        auto threads=[s[@"threads"]unsignedLongLongValue];if(!threads||threads%32||p.threadExecutionWidth!=32||threads>p.maxTotalThreadsPerThreadgroup||p.staticThreadgroupMemoryLength>device.maxThreadgroupMemoryLength)return fail(@"unsupported schedule");
        for(NSDictionary*b in s[@"bindings"]){auto slot=[b[@"slot"]unsignedIntegerValue];if(slot>=buffers.count||[b[@"offset"]unsignedIntegerValue]!=0||[b[@"bytes"]unsignedIntegerValue]!=buffers[slot].length)return fail(@"binding byte mismatch");}
        [pipelines addObject:p];
    }
    NSDictionary*tail=plan[@"overhead"];
    auto tail_source=[NSString stringWithContentsOfFile:tail[@"source"] encoding:NSUTF8StringEncoding error:&error];if(!tail_source)return fail(error.description);
    auto tail_lib=[device newLibraryWithSource:tail_source options:options error:&error];if(!tail_lib)return fail(error.description);
    auto tail_fn=[tail_lib newFunctionWithName:tail[@"entry"]];if(!tail_fn)return fail(@"missing final norm entry");
    auto tail_pipeline=[device newComputePipelineStateWithFunction:tail_fn error:&error];if(!tail_pipeline)return fail(error.description);
    auto tail_output=[device newBufferWithLength:[tail[@"bytes"]unsignedIntegerValue] options:MTLResourceStorageModeShared];
    if(tail_pipeline.threadExecutionWidth!=32||[tail[@"threads"]unsignedIntegerValue]>tail_pipeline.maxTotalThreadsPerThreadgroup||!tail_output)return fail(@"unsupported tail pipeline");
    auto queue=[device newCommandQueue];
    size_t nextBank=0;NSMutableArray*sampleLayers=[NSMutableArray new];
auto run=[&](bool overhead){size_t bank=nextBank++%sets.count;NSMutableArray<id<MTLBuffer>>*buffers=sets[bank];
        auto start=std::chrono::steady_clock::now();auto cb=[queue commandBuffer];
        if(!overhead){auto ce=[cb computeCommandEncoder];
            for(NSUInteger i=0;i<stages.count;i++){
                NSDictionary*s=stages[i];NSArray*grid=s[@"grid"],*bindings=s[@"bindings"];
                if(i)[ce memoryBarrierWithScope:MTLBarrierScopeBuffers];
                [ce setComputePipelineState:pipelines[i]];
                for(NSUInteger j=0;j<bindings.count;j++)[ce setBuffer:buffers[[bindings[j][@"slot"]unsignedIntegerValue]] offset:0 atIndex:j];
                [ce dispatchThreadgroups:MTLSizeMake([grid[0]unsignedIntegerValue],[grid[1]unsignedIntegerValue],1) threadsPerThreadgroup:MTLSizeMake([s[@"threads"]unsignedIntegerValue],1,1)];
            }[ce endEncoding];
        } else {
            auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:tail_pipeline];
            [ce setBuffer:buffers[[tail[@"input"]unsignedIntegerValue]] offset:0 atIndex:0];
            [ce setBuffer:buffers[[tail[@"gain"]unsignedIntegerValue]] offset:0 atIndex:1];
            [ce setBuffer:tail_output offset:0 atIndex:2];
            [ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake([tail[@"threads"]unsignedIntegerValue],1,1)];[ce endEncoding];
        }
        [cb commit];[cb waitUntilCompleted];if(cb.status!=MTLCommandBufferStatusCompleted){fail(cb.error.description);exit(1);}
        double gpu=(cb.GPUEndTime-cb.GPUStartTime)*1e6;double host=std::chrono::duration<double,std::micro>(std::chrono::steady_clock::now()-start).count();
        if(!std::isfinite(gpu)||gpu<0){fail(@"invalid timestamp");exit(1);}return std::pair<double,double>{gpu,host};
    };
    run(false);
    if(std::string(argv[2])=="benchmark"){
        if(const char*path=getenv("LASER_TILE_CONDITIONER")){
            auto lib=dlopen(path,RTLD_NOW);if(!lib)return fail(@(dlerror()));
            auto condition=(void(*)(const char*))dlsym(lib,"tc_prefill_condition");
            const char*source=getenv("LASER_TILE_CONDITION_SOURCE");if(!condition||!source)return fail(@"missing conditioner symbol/source");condition(source);
        }
        for(bool overhead:{false}){
            if(overhead && [plan[@"cache_len"]intValue]==0)continue;
            auto start=std::chrono::steady_clock::now();int warm=0;
            do{@autoreleasepool{run(overhead);}warm++;}while(warm<5||std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count()<.25||nextBank%sets.count);
            NSArray*before=load();NSMutableArray*g=[NSMutableArray new],*h=[NSMutableArray new];std::vector<double>samples;
            nextBank=0;[sampleLayers removeAllObjects];
            for(int i=0;i<28;i++){@autoreleasepool{[sampleLayers addObject:@(2+nextBank%sets.count)];auto r=run(overhead);samples.push_back(r.first);[g addObject:@(r.first)];[h addObject:@(r.second)];}}
            std::sort(samples.begin(),samples.end());json(@{@"kind":overhead?@"lm_head_free_overhead":@"compiler_layer",@"device":device.name,@"median_us":@((samples[13]+samples[14])/2),@"p10_us":@(samples[2]),@"p90_us":@(samples[25]),@"samples_us":g,@"sample_layers":sampleLayers,@"host_samples_us":h,@"warmup":@(warm),@"load_before":before,@"load_after":load(),@"unofficial":@YES,@"dispatches":overhead?@1:@(stages.count),@"overhead_meaning":@"compiler-emitted final RMSNorm, no lm-head or sampling"});
        }
    }else json(@{@"kind":@"layer_correctness_run",@"device":device.name,@"dispatches":@(stages.count)});
    for(NSUInteger bank=0;bank<plans.count;bank++){NSArray*decls=plans[bank][@"buffers"];NSMutableArray<id<MTLBuffer>>*buffers=sets[bank];for(NSUInteger i=0;i<decls.count;i++)if([decls[i][@"write"]boolValue]){
        NSData*image=[NSData dataWithBytes:buffers[i].contents length:buffers[i].length];if(![image writeToFile:decls[i][@"path"] options:NSDataWritingAtomic error:&error])return fail(error.description);
    }
    }return 0;
}}
