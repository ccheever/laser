#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static int fail(NSString *message) {
    fprintf(stderr, "%s\n", message.UTF8String);
    return 1;
}

#include "attention_driver.m"

// Each command buffer holds one dispatch. The optional benchmark reuses the
// compiled pipeline and buffers, and retains every device timestamp interval.
int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc == 3 && strcmp(argv[1], "--attention-plan") == 0) return run_attention_plan(argv[2]);
        if (argc < 8) return fail(@"expected source, entry, grid, threads, matrix flag, and buffers");
        NSUInteger gx = strtoull(argv[3], NULL, 10);
        NSUInteger gy = strtoull(argv[4], NULL, 10);
        NSUInteger threads = strtoull(argv[5], NULL, 10);
        BOOL matrices = atoi(argv[6]) != 0;
        NSUInteger count = strtoull(argv[7], NULL, 10);
        const char *run_arg = getenv("LASER_TILE_BENCH_RUNS");
        NSUInteger runs = run_arg ? strtoull(run_arg, NULL, 10) : 1;
        if (runs != 1 && (runs < 20 || runs > 10000)) return fail(@"invalid benchmark sample count");
        if (count > 31 || argc != 8 + 3 * count || !gx || !gy || !threads)
            return fail(@"invalid dispatch or binding arguments");
        id<MTLDevice> device = MTLCreateSystemDefaultDevice();
        if (!device) return fail(@"no Metal device available");
        NSError *error = nil;
        NSString *source = [NSString stringWithContentsOfFile:@(argv[1]) encoding:NSUTF8StringEncoding error:&error];
        if (!source) return fail(error.localizedDescription);
        MTLCompileOptions *options = [MTLCompileOptions new];
        options.languageVersion = MTLLanguageVersion4_0;
        options.mathMode = MTLMathModeSafe;
        options.mathFloatingPointFunctions = MTLMathFloatingPointFunctionsPrecise;
        id<MTLLibrary> library = [device newLibraryWithSource:source options:options error:&error];
        if (!library) return fail(error.localizedDescription);
        id<MTLFunction> function = [library newFunctionWithName:@(argv[2])];
        if (!function) return fail(@"kernel entry not found");
        id<MTLComputePipelineState> pipeline = [device newComputePipelineStateWithFunction:function error:&error];
        if (!pipeline) return fail(error.localizedDescription);
        if (threads > pipeline.maxTotalThreadsPerThreadgroup || threads > device.maxThreadsPerThreadgroup.width)
            return fail(@"schedule exceeds pipeline/device threads per threadgroup");
        if (pipeline.staticThreadgroupMemoryLength > device.maxThreadgroupMemoryLength)
            return fail(@"schedule exceeds device threadgroup memory");
        if (pipeline.threadExecutionWidth != 32)
            return fail(@"checked tile programs require a 32-lane SIMD execution width");
        if (matrices && threads % 32 != 0)
            return fail(@"matrix lowering requires full 32-lane SIMD groups");
        NSMutableArray<id<MTLBuffer>> *buffers = [NSMutableArray new];
        for (NSUInteger i = 0; i < count; ++i) {
            const char *path = argv[8 + 3 * i];
            NSUInteger length = strtoull(argv[9 + 3 * i], NULL, 10);
            NSData *data = [NSData dataWithContentsOfFile:@(path) options:0 error:&error];
            if (!data) return fail(error.localizedDescription);
            if (!length || data.length != length) return fail(@"buffer file has wrong byte length");
            if (length > device.maxBufferLength) return fail(@"buffer exceeds device maximum length");
            id<MTLBuffer> buffer = [device newBufferWithBytes:data.bytes length:length options:MTLResourceStorageModeShared];
            if (!buffer) return fail(@"Metal buffer allocation failed");
            [buffers addObject:buffer];
        }
        id<MTLCommandQueue> queue = [device newCommandQueue];
        __block id<MTLCommandBuffer> command = nil;
        double (^submit)(void) = ^double {
            command = [queue commandBuffer];
            if (!command) { fail(@"could not allocate Metal command buffer"); return -1; }
            id<MTLComputeCommandEncoder> encoder = [command computeCommandEncoder];
            if (!encoder) { fail(@"could not allocate Metal encoder"); return -1; }
            [encoder setComputePipelineState:pipeline];
            for (NSUInteger i = 0; i < count; ++i) [encoder setBuffer:buffers[i] offset:0 atIndex:i];
            [encoder dispatchThreadgroups:MTLSizeMake(gx, gy, 1) threadsPerThreadgroup:MTLSizeMake(threads, 1, 1)];
            [encoder endEncoding];
            [command commit];
            [command waitUntilCompleted];
            if (command.status != MTLCommandBufferStatusCompleted) { fail(command.error.localizedDescription ?: @"GPU execution failed"); return -1; }
            return command.GPUEndTime-command.GPUStartTime;
        };
        NSUInteger warmup = 0;
        if (runs > 1) {
            struct timespec start, now;
            clock_gettime(CLOCK_MONOTONIC, &start);
            do {
                @autoreleasepool { if (!(submit() > 0)) return fail(@"invalid warmup dispatch"); }
                warmup++;
                clock_gettime(CLOCK_MONOTONIC, &now);
            } while (warmup < 5 || (now.tv_sec-start.tv_sec)+(now.tv_nsec-start.tv_nsec)*1e-9 < 0.25);
        }
        double load_before[3] = {0}, load_after[3] = {0};
        getloadavg(load_before, 3);
        NSMutableArray<NSNumber*> *samples = [NSMutableArray new];
        for (NSUInteger i = 0; i < runs; i++) @autoreleasepool {
            double seconds = submit();
            if (!(seconds > 0)) return fail(@"invalid device timestamp interval");
            [samples addObject:@(seconds)];
        }
        getloadavg(load_after, 3);
        for (NSUInteger i = 0; i < count; ++i) {
            if (strcmp(argv[10 + 3 * i], "w") != 0) continue;
            id<MTLBuffer> buffer = buffers[i];
            NSData *data = [NSData dataWithBytes:buffer.contents length:buffer.length];
            if (![data writeToFile:@(argv[8 + 3 * i]) options:NSDataWritingAtomic error:&error]) return fail(error.localizedDescription);
        }
        printf("device=%s\nstart=%.17g\nend=%.17g\nseconds=%.17g\n",
               device.name.UTF8String, command.GPUStartTime, command.GPUEndTime,
               command.GPUEndTime - command.GPUStartTime);
        printf("warmup=%lu\nload_before=%.9g,%.9g,%.9g\nload_after=%.9g,%.9g,%.9g\nsamples=",
               (unsigned long)warmup, load_before[0],load_before[1],load_before[2],load_after[0],load_after[1],load_after[2]);
        for (NSUInteger i = 0; i < samples.count; i++) printf("%s%.17g", i ? "," : "", samples[i].doubleValue);
        puts("");
        return 0;
    }
}
