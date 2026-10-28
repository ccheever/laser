// The tuner owns this driver so the checked single- and two-stage plans use
// identical conditioning. Each sample is one complete command buffer.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
static int fail(NSString *message) { fprintf(stderr,"%s\n",message.UTF8String); return 1; }
int main(int argc, const char **argv) { @autoreleasepool {
    if (argc != 3) return fail(@"expected plan and runs");
    NSUInteger runs = strtoull(argv[2],NULL,10);
    if (runs != 1 && (runs < 20 || runs > 10000)) return fail(@"invalid runs");
    NSError *error = nil;
    NSData *manifest = [NSData dataWithContentsOfFile:@(argv[1]) options:0 error:&error];
    if (!manifest) return fail(error.localizedDescription);
    NSDictionary *plan = [NSJSONSerialization JSONObjectWithData:manifest options:0 error:&error];
    if (![plan isKindOfClass:NSDictionary.class]) return fail(@"invalid plan");
    NSArray *decls = plan[@"buffers"], *stages = plan[@"stages"];
    if (!decls.count || decls.count > 31 || !stages.count || stages.count > 2) return fail(@"invalid plan size");
    id<MTLDevice> device = MTLCreateSystemDefaultDevice();
    if (!device) return fail(@"no Metal device");
    NSMutableArray<id<MTLBuffer>> *buffers = [NSMutableArray new];
    for (NSDictionary *d in decls) {
        NSUInteger bytes = [d[@"bytes"] unsignedLongLongValue];
        NSData *data = [NSData dataWithContentsOfFile:d[@"path"] options:0 error:&error];
        if (!bytes || !data || data.length != bytes || bytes > device.maxBufferLength) return fail(@"invalid binding byte length");
        id<MTLBuffer> b = [device newBufferWithBytes:data.bytes length:bytes options:MTLResourceStorageModeShared];
        if (!b) return fail(@"allocation failed");
        [buffers addObject:b];
    }
    MTLCompileOptions *options = [MTLCompileOptions new];
    options.languageVersion = MTLLanguageVersion4_0;
    options.mathMode = MTLMathModeSafe;
    options.mathFloatingPointFunctions = MTLMathFloatingPointFunctionsPrecise;
    NSMutableArray<id<MTLComputePipelineState>> *pipelines = [NSMutableArray new];
    for (NSDictionary *s in stages) {
        NSString *source = [NSString stringWithContentsOfFile:s[@"source"] encoding:NSUTF8StringEncoding error:&error];
        if (!source) return fail(error.localizedDescription);
        id<MTLLibrary> library = [device newLibraryWithSource:source options:options error:&error];
        if (!library) return fail(error.localizedDescription);
        id<MTLFunction> function = [library newFunctionWithName:s[@"entry"]];
        if (!function) return fail(@"missing entry");
        id<MTLComputePipelineState> pipeline = [device newComputePipelineStateWithFunction:function error:&error];
        if (!pipeline) return fail(error.localizedDescription);
        NSUInteger threads = [s[@"threads"] unsignedLongLongValue];
        if (!threads || threads > pipeline.maxTotalThreadsPerThreadgroup || threads > device.maxThreadsPerThreadgroup.width
            || pipeline.threadExecutionWidth != 32 || pipeline.staticThreadgroupMemoryLength > device.maxThreadgroupMemoryLength) return fail(@"unsupported pipeline schedule");
        NSArray *grid = s[@"grid"], *bindings = s[@"bindings"];
        if (grid.count != 2 || ![grid[0] unsignedLongLongValue] || ![grid[1] unsignedLongLongValue] || bindings.count > 31) return fail(@"invalid dispatch");
        for (NSNumber *i in bindings) if (i.unsignedLongLongValue >= buffers.count) return fail(@"invalid binding index");
        [pipelines addObject:pipeline];
    }
    id<MTLCommandQueue> queue = [device newCommandQueue];
    __block id<MTLCommandBuffer> command = nil;
    double (^submit)(void) = ^double {
        command = [queue commandBuffer];
        id<MTLComputeCommandEncoder> encoder = [command computeCommandEncoder];
        if (!command || !encoder) { fail(@"command allocation failed"); return -1; }
        for (NSUInteger i=0;i<stages.count;i++) {
            NSDictionary *s=stages[i]; NSArray *bindings=s[@"bindings"], *grid=s[@"grid"];
            if (i) [encoder memoryBarrierWithScope:MTLBarrierScopeBuffers];
            [encoder setComputePipelineState:pipelines[i]];
            for (NSUInteger slot=0;slot<bindings.count;slot++) [encoder setBuffer:buffers[[bindings[slot] unsignedIntegerValue]] offset:0 atIndex:slot];
            [encoder dispatchThreadgroups:MTLSizeMake([grid[0] unsignedLongLongValue],[grid[1] unsignedLongLongValue],1)
                threadsPerThreadgroup:MTLSizeMake([s[@"threads"] unsignedLongLongValue],1,1)];
        }
        [encoder endEncoding]; [command commit]; [command waitUntilCompleted];
        if (command.status != MTLCommandBufferStatusCompleted) { fail(command.error.localizedDescription ?: @"GPU execution failed"); return -1; }
        return command.GPUEndTime-command.GPUStartTime;
    };
    NSUInteger warmup=0;
    if (runs>1) {
        struct timespec start,now; clock_gettime(CLOCK_MONOTONIC,&start);
        do {
            @autoreleasepool { if (!(submit()>0)) return fail(@"invalid warmup timestamp"); }
            warmup++; clock_gettime(CLOCK_MONOTONIC,&now);
        } while (warmup<5 || (now.tv_sec-start.tv_sec)+(now.tv_nsec-start.tv_nsec)*1e-9<0.25);
    }
    double before[3]={0},after[3]={0}; getloadavg(before,3);
    NSMutableArray<NSNumber*> *samples=[NSMutableArray new];
    for (NSUInteger i=0;i<runs;i++) @autoreleasepool {
        double seconds=submit(); if (!(seconds>0)) return fail(@"invalid timestamp"); [samples addObject:@(seconds)];
    }
    getloadavg(after,3);
    for (NSUInteger i=0;i<decls.count;i++) {
        if (![decls[i][@"write"] boolValue]) continue;
        id<MTLBuffer> b=buffers[i]; NSData *data=[NSData dataWithBytes:b.contents length:b.length];
        if (![data writeToFile:decls[i][@"path"] options:NSDataWritingAtomic error:&error]) return fail(error.localizedDescription);
    }
    printf("device=%s\nstart=%.17g\nend=%.17g\nseconds=%.17g\n",device.name.UTF8String,command.GPUStartTime,command.GPUEndTime,command.GPUEndTime-command.GPUStartTime);
    printf("warmup=%lu\nload_before=%.9g,%.9g,%.9g\nload_after=%.9g,%.9g,%.9g\nsamples=",(unsigned long)warmup,before[0],before[1],before[2],after[0],after[1],after[2]);
    for (NSUInteger i=0;i<samples.count;i++) printf("%s%.17g",i?",":"",samples[i].doubleValue);
    puts(""); return 0;
} }
