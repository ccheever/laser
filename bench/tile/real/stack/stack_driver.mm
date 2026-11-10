// @ref LLP 0010#575-the-bar — UNCHECKED interlayer plan; checked individual shader patterns.
#include "decode_common.h"
#include <fstream>
static int slot(NSArray*decls,NSString*name){for(NSUInteger i=0;i<decls.count;i++)if([decls[i][@"name"]isEqual:name])return int(i);throw std::runtime_error("missing binding");}
static id<MTLBuffer>read_buffer(id<MTLDevice>d,NSString*path,size_t bytes){
    auto image=[NSData dataWithContentsOfFile:path];if(!image||image.length!=bytes)throw std::runtime_error("exact buffer length");
    auto b=[d newBufferWithBytes:image.bytes length:bytes options:MTLResourceStorageModeShared];if(!b)throw std::runtime_error("allocation");return b;
}
static void write_buffer(NSString*path,id<MTLBuffer>b){
    NSError*error=nil;auto data=[NSData dataWithBytes:b.contents length:b.length];
    if(![data writeToFile:path options:NSDataWritingAtomic error:&error])throw std::runtime_error(error.description.UTF8String);
}
int main(int argc,char**argv){@autoreleasepool{try{
    if(argc!=4)return 1;bool chain=std::string(argv[2])=="chain",benchmark=std::string(argv[3])=="benchmark";
    NSError*error=nil;auto manifest=[NSJSONSerialization JSONObjectWithData:[NSData dataWithContentsOfFile:@(argv[1])] options:0 error:&error];
    if(!manifest)throw std::runtime_error("manifest");
    NSMutableArray*plans=[NSMutableArray new],*banks=[NSMutableArray new],*bankPipelines=[NSMutableArray new];
    auto device=MTLCreateSystemDefaultDevice();auto queue=[device newCommandQueue];
    MTLCompileOptions*options=[MTLCompileOptions new];options.languageVersion=MTLLanguageVersion4_0;options.mathMode=MTLMathModeSafe;options.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
    NSMutableDictionary*cache=[NSMutableDictionary new];
    auto compile=[&](NSDictionary*s){
        NSString*key=[s[@"source"]stringByAppendingString:s[@"entry"]];id<MTLComputePipelineState>p=cache[key];
        if(!p){auto source=[NSString stringWithContentsOfFile:s[@"source"] encoding:NSUTF8StringEncoding error:&error];
            auto lib=[device newLibraryWithSource:source options:options error:&error];if(!lib)throw std::runtime_error(error.description.UTF8String);
            auto fn=[lib newFunctionWithName:s[@"entry"]];p=[device newComputePipelineStateWithFunction:fn error:&error];
            if(!p)throw std::runtime_error(error.description.UTF8String);cache[key]=p;}
        auto threads=[s[@"threads"]unsignedIntegerValue];
        if(!threads||threads%32||p.threadExecutionWidth!=32||threads>p.maxTotalThreadsPerThreadgroup||p.staticThreadgroupMemoryLength>device.maxThreadgroupMemoryLength)throw std::runtime_error("schedule");
        return p;
    };
    uint64_t resident=0,weights=0;std::vector<int>inputs,outputs;
    for(NSString*path in manifest[@"plans"]){
        auto plan=[NSJSONSerialization JSONObjectWithData:[NSData dataWithContentsOfFile:path] options:0 error:&error];
        if(!plan||[plan[@"command_buffers"]intValue]!=1||[plan[@"cache_len"]intValue]!=1023||[plan[@"stages"]count]!=6)throw std::runtime_error("layer plan");
        NSArray*decls=plan[@"buffers"];NSMutableArray*buffers=[NSMutableArray new];
        inputs.push_back(slot(decls,@"x"));outputs.push_back(slot(decls,@"out"));
        for(NSDictionary*decl in decls){auto bytes=[decl[@"bytes"]unsignedLongLongValue];
            if(!bytes||bytes>device.maxBufferLength)throw std::runtime_error("length");resident+=bytes;
            if([@[@"qkv",@"o",@"gu",@"down"]containsObject:decl[@"name"]])weights+=bytes;
            [buffers addObject:read_buffer(device,decl[@"path"],bytes)];}
        if(chain&&banks.count){auto previous=banks.lastObject;auto source=previous[outputs[banks.count-1]];
            if([source length]!=[buffers[inputs.back()]length])throw std::runtime_error("chain shape");
            buffers[inputs.back()]=source;}
        NSMutableArray*pipes=[NSMutableArray new];
        for(NSDictionary*s in plan[@"stages"]){[pipes addObject:compile(s)];
            for(NSDictionary*b in s[@"bindings"]){auto index=[b[@"slot"]unsignedIntegerValue];
                if(index>=buffers.count||[b[@"offset"]intValue]!=0||[b[@"bytes"]unsignedLongLongValue]!=[buffers[index]length])throw std::runtime_error("binding bytes");}}
        [plans addObject:plan];[banks addObject:buffers];[bankPipelines addObject:pipes];
    }
    if(banks.count!=16)throw std::runtime_error("sixteen layers required");
    auto tail=plans.lastObject[@"overhead"];auto tailPipeline=compile(tail);
    auto gain=read_buffer(device,manifest[@"final_gain"],8192);auto final=[device newBufferWithLength:8192 options:MTLResourceStorageModeShared];
    auto run=[&](bool norm){return submit(queue,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];
        for(NSUInteger layer=0;layer<16;layer++){NSArray*stages=plans[layer][@"stages"],*buffers=banks[layer],*pipes=bankPipelines[layer];
            for(NSUInteger i=0;i<stages.count;i++){NSDictionary*s=stages[i];NSArray*grid=s[@"grid"],*bindings=s[@"bindings"];
                if(layer||i)[ce memoryBarrierWithScope:MTLBarrierScopeBuffers];[ce setComputePipelineState:pipes[i]];
                for(NSUInteger j=0;j<bindings.count;j++)[ce setBuffer:buffers[[bindings[j][@"slot"]unsignedIntegerValue]] offset:0 atIndex:j];
                [ce dispatchThreadgroups:MTLSizeMake([grid[0]unsignedIntegerValue],[grid[1]unsignedIntegerValue],1) threadsPerThreadgroup:MTLSizeMake([s[@"threads"]unsignedIntegerValue],1,1)];}}
        if(norm){[ce memoryBarrierWithScope:MTLBarrierScopeBuffers];[ce setComputePipelineState:tailPipeline];
            [ce setBuffer:banks.lastObject[outputs.back()] offset:0 atIndex:0];[ce setBuffer:gain offset:0 atIndex:1];[ce setBuffer:final offset:0 atIndex:2];
            [ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];}
        [ce endEncoding];});};
    if(benchmark){for(bool norm:{false,true}){auto result=[measure([&](){return run(norm);},norm?97:96)mutableCopy];
        result[@"kind"]=norm?@"tile_chain_final_norm":@"tile_chain_body";result[@"command_buffers"]=@1;
        result[@"unchecked"]=@YES;result[@"projection_bytes"]=@(weights);result[@"resident_declared_bytes"]=@(resident);emit(result);}}
    else {run(true);emit(@{@"kind":chain?@"chain_validation_run":@"teacher_forced_validation_run",@"unchecked":@YES,@"command_buffers":@1,@"dispatches":@97,@"projection_bytes":@(weights)});}
    // Diagnostics once AFTER all timed invocations, never inside a device sample.
    NSString*prefix=chain?@"chain-":@"teacher-";
    for(NSUInteger layer=0;layer<16;layer++){NSArray*decls=plans[layer][@"buffers"],*buffers=banks[layer];
        NSString*directory=[decls[0][@"path"]stringByDeletingLastPathComponent];
        for(NSUInteger i=0;i<decls.count;i++)if([decls[i][@"write"]boolValue])write_buffer([directory stringByAppendingPathComponent:[[prefix stringByAppendingString:decls[i][@"name"]]stringByAppendingString:@".f32bin"]],buffers[i]);}
    write_buffer([manifest[@"output"]stringByAppendingString:chain?@".chain":@".teacher"],final);
    return 0;
}catch(const std::exception&e){fprintf(stderr,"stack: %s\n",e.what());return 2;}}}
