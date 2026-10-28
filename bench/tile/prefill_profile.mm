// Stage diagnostics on already checked/exported programs and resident inputs.
#include "decode_common.h"
#include <dlfcn.h>
int main(int argc,char**argv){@autoreleasepool{
    if(argc<2)return 2;NSError*error=nil;auto bytes=[NSData dataWithContentsOfFile:@(argv[1])];
    NSDictionary*plan=[NSJSONSerialization JSONObjectWithData:bytes options:0 error:&error];if(!plan)return 2;
    auto d=MTLCreateSystemDefaultDevice();auto queue=[d newCommandQueue];NSArray*decls=plan[@"buffers"],*stages=plan[@"stages"];
    NSMutableArray*buffers=[NSMutableArray new],*initial=[NSMutableArray new];
    for(NSDictionary*r in decls){NSData*data=[NSData dataWithContentsOfFile:r[@"path"]];if(data.length!=[r[@"bytes"]unsignedLongLongValue])return 3;[buffers addObject:buffer(d,data.length,data.bytes)];[initial addObject:data];}
    for(NSUInteger si=0;si<stages.count;si++){
        NSDictionary*s=stages[si];if(argc>2&&std::string(argv[2])!=[s[@"entry"]UTF8String])continue;
        NSString*src=[NSString stringWithContentsOfFile:s[@"source"] encoding:NSUTF8StringEncoding error:&error];
        MTLCompileOptions*opt=[MTLCompileOptions new];opt.languageVersion=MTLLanguageVersion4_0;opt.mathMode=MTLMathModeSafe;opt.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
        auto lib=[d newLibraryWithSource:src options:opt error:&error];if(!lib){fprintf(stderr,"%s\n",error.description.UTF8String);return 3;}
        auto fn=[lib newFunctionWithName:s[@"entry"]];auto p=[d newComputePipelineStateWithFunction:fn error:&error];if(!p)return 3;
        auto run=[&](){return submit(queue,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];NSArray*bindings=s[@"bindings"],*grid=s[@"grid"];for(NSUInteger i=0;i<bindings.count;i++)[ce setBuffer:buffers[[bindings[i][@"slot"]unsignedIntegerValue]] offset:0 atIndex:i];[ce dispatchThreadgroups:MTLSizeMake([grid[0]unsignedIntegerValue],[grid[1]unsignedIntegerValue],1) threadsPerThreadgroup:MTLSizeMake([s[@"threads"]unsignedIntegerValue],1,1)];[ce endEncoding];});};
        run();if(const char*path=getenv("LASER_TILE_CONDITIONER")){auto handle=dlopen(path,RTLD_NOW);if(!handle)return 4;auto condition=(void(*)(const char*))dlsym(handle,"tc_prefill_condition");if(!condition||!getenv("LASER_TILE_CONDITION_SOURCE"))return 4;condition(getenv("LASER_TILE_CONDITION_SOURCE"));}
        NSMutableDictionary*result=[measure(run)mutableCopy];size_t checked=0;
        for(NSDictionary*b in s[@"bindings"])if([b[@"access"]isEqual:@"write"]){auto slot=[b[@"slot"]unsignedIntegerValue];id<MTLBuffer>actual=buffers[slot];NSData*expected=initial[slot];if(actual.length!=expected.length||memcmp(actual.contents,expected.bytes,actual.length)){fprintf(stderr,"profile output differs: %s\n",[s[@"entry"]UTF8String]);return 5;}checked+=actual.length;}
        result[@"kind"]=@"prefill_stage_diagnostic";result[@"entry"]=s[@"entry"];result[@"checked_output_bytes"]=@(checked);result[@"static_threadgroup_bytes"]=@(p.staticThreadgroupMemoryLength);result[@"meaning"]=@"single-dispatch span including its command-buffer overhead; do not sum as layer timing";emit(result);
    }return 0;
}}
