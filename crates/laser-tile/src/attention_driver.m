// Included in driver.m by host.rs, and covered by the driver content hash.
// This is a dependency sequence, not a cross-threadgroup synchronization trick.
static int run_attention_plan(const char *path) {
    NSError *error = nil;
    NSData *manifest = [NSData dataWithContentsOfFile:@(path) options:0 error:&error];
    if (!manifest) return fail(error.localizedDescription);
    NSDictionary *plan = [NSJSONSerialization JSONObjectWithData:manifest options:0 error:&error];
    if (![plan isKindOfClass:[NSDictionary class]]) return fail(@"invalid attention plan");
    NSArray *decls = plan[@"buffers"], *stages = plan[@"stages"];
    if (decls.count != 5 || stages.count != 2) return fail(@"attention requires five allocations and two stages");
    id<MTLDevice> device = MTLCreateSystemDefaultDevice();
    if (!device) return fail(@"no Metal device available");
    NSMutableArray<id<MTLBuffer>> *buffers = [NSMutableArray new];
    for (NSDictionary *decl in decls) {
        NSUInteger bytes = [decl[@"bytes"] unsignedLongLongValue];
        NSData *data = [NSData dataWithContentsOfFile:decl[@"path"] options:0 error:&error];
        if (!data || !bytes || bytes != data.length || bytes > device.maxBufferLength)
            return fail(@"attention binding has invalid exact byte length");
        id<MTLBuffer> buffer = [device newBufferWithBytes:data.bytes length:bytes options:MTLResourceStorageModeShared];
        if (!buffer) return fail(@"attention buffer allocation failed");
        [buffers addObject:buffer];
    }
    MTLCompileOptions *options = [MTLCompileOptions new];
    options.languageVersion = MTLLanguageVersion4_0;
    options.mathMode = MTLMathModeSafe;
    options.mathFloatingPointFunctions = MTLMathFloatingPointFunctionsPrecise;
    NSMutableArray<id<MTLComputePipelineState>> *pipelines = [NSMutableArray new];
    for (NSDictionary *stage in stages) {
        NSString *source = [NSString stringWithContentsOfFile:stage[@"source"] encoding:NSUTF8StringEncoding error:&error];
        if (!source) return fail(error.localizedDescription);
        id<MTLLibrary> library = [device newLibraryWithSource:source options:options error:&error];
        if (!library) return fail(error.localizedDescription);
        id<MTLFunction> function = [library newFunctionWithName:stage[@"entry"]];
        if (!function) return fail(@"missing attention entry");
        id<MTLComputePipelineState> pipeline = [device newComputePipelineStateWithFunction:function error:&error];
        if (!pipeline) return fail(error.localizedDescription);
        NSUInteger threads = [stage[@"threads"] unsignedLongLongValue];
        if (!threads || threads % 32 || threads > pipeline.maxTotalThreadsPerThreadgroup || threads > device.maxThreadsPerThreadgroup.width
            || pipeline.threadExecutionWidth != 32 || pipeline.staticThreadgroupMemoryLength > device.maxThreadgroupMemoryLength)
            return fail(@"unsupported attention schedule on this pipeline/device");
        NSArray *grid = stage[@"grid"], *bindings = stage[@"bindings"];
        if (grid.count != 2 || ![grid[0] unsignedLongLongValue] || ![grid[1] unsignedLongLongValue] || bindings.count > 31)
            return fail(@"invalid attention dispatch");
        for (NSNumber *binding in bindings) if (binding.unsignedLongLongValue >= buffers.count) return fail(@"invalid attention slot");
        [pipelines addObject:pipeline];
    }
    id<MTLCommandQueue> queue = [device newCommandQueue];
    id<MTLCommandBuffer> command = [queue commandBuffer];
    id<MTLComputeCommandEncoder> encoder = [command computeCommandEncoder];
    if (!command || !encoder) return fail(@"cannot create attention command buffer/encoder");
    for (NSUInteger s = 0; s < stages.count; ++s) {
        NSDictionary *stage = stages[s];
        NSArray *bindings = stage[@"bindings"], *grid = stage[@"grid"];
        if (s) [encoder memoryBarrierWithScope:MTLBarrierScopeBuffers];
        [encoder setComputePipelineState:pipelines[s]];
        for (NSUInteger slot = 0; slot < bindings.count; ++slot)
            [encoder setBuffer:buffers[[bindings[slot] unsignedIntegerValue]] offset:0 atIndex:slot];
        [encoder dispatchThreadgroups:MTLSizeMake([grid[0] unsignedLongLongValue],[grid[1] unsignedLongLongValue],1)
                threadsPerThreadgroup:MTLSizeMake([stage[@"threads"] unsignedLongLongValue],1,1)];
    }
    [encoder endEncoding];
    [command commit];
    [command waitUntilCompleted];
    if (command.status != MTLCommandBufferStatusCompleted) return fail(command.error.localizedDescription ?: @"attention GPU execution failed");
    for (NSUInteger i = 0; i < decls.count; ++i) {
        if (![decls[i][@"write"] boolValue]) continue;
        id<MTLBuffer> buffer = buffers[i];
        NSData *data = [NSData dataWithBytes:buffer.contents length:buffer.length];
        if (![data writeToFile:decls[i][@"path"] options:NSDataWritingAtomic error:&error]) return fail(error.localizedDescription);
    }
    printf("device=%s\nstart=%.17g\nend=%.17g\nseconds=%.17g\n", device.name.UTF8String,
        command.GPUStartTime,command.GPUEndTime,command.GPUEndTime-command.GPUStartTime);
    return 0;
}
