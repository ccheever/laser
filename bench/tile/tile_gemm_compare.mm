// Same buffers, timestamp clock and validation as BAR; optional explicit SG conditioning.
// The only borrowed entry point is unused; its implicit main return is irrelevant here.
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type"
#define main tc0_benchmark_main
#include "metal_bench.mm"
#undef main
#pragma clang diagnostic pop

int main(int argc, const char **argv) { @autoreleasepool {
    if (argc != 9) {
        fprintf(stderr, "usage: tile-gemm-compare M N K BM BN generated.metal MPS|MPP|generated isolated|after-SG\n");
        return 2;
    }
    int M=atoi(argv[1]),N=atoi(argv[2]),K=atoi(argv[3]),BM=atoi(argv[4]),BN=atoi(argv[5]);
    NSString *arm=@(argv[7]), *protocol=@(argv[8]);
    if(M<=0||N<=0||K<=0||BM<=0||BN<=0||M%64||N%64||K%32 ||
       ![@[@"MPS",@"MPP",@"generated"] containsObject:arm] ||
       ![@[@"isolated",@"after-SG"] containsObject:protocol]) return 2;
    auto d=MTLCreateSystemDefaultDevice(); if(!d) return 3;
    auto q=[d newCommandQueue];NSError *error=nil;
    NSString *hand=[NSString stringWithContentsOfFile:@"bench/tile/kernels.metal" encoding:NSUTF8StringEncoding error:&error];
    auto handLibrary=library(d,hand,&error); if(!handLibrary){fprintf(stderr,"%s\n",error.description.UTF8String);return 3;}
    id<MTLComputePipelineState> generated=nil;
    if([arm isEqual:@"generated"]){
        NSString *source=[NSString stringWithContentsOfFile:@(argv[6]) encoding:NSUTF8StringEncoding error:&error];
        auto options=[MTLCompileOptions new];options.languageVersion=MTLLanguageVersion4_0;
        options.mathMode=MTLMathModeSafe;options.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
        auto l=[d newLibraryWithSource:source options:options error:&error];
        if(!l){fprintf(stderr,"%s\n",error.description.UTF8String);return 3;}
        generated=pipeline(d,l,@"tile_gemm");
    }
    auto a=[d newBufferWithLength:2ll*M*K options:MTLResourceStorageModeShared];
    auto b=[d newBufferWithLength:2ll*K*N options:MTLResourceStorageModeShared];
    auto c=[d newBufferWithLength:4ll*M*N options:MTLResourceStorageModeShared];
    uint32_t rng=0x12345678;auto rv=[&](){rng^=rng<<13;rng^=rng>>17;rng^=rng<<5;return (__fp16)((int(rng&65535)-32768)/65536.0f);};
    for(int i=0;i<M*K;i++)((__fp16*)a.contents)[i]=rv();
    for(int i=0;i<K*N;i++)((__fp16*)b.contents)[i]=rv();
    uint32_t dims[4]={uint32_t(M),uint32_t(N),uint32_t(K),0};
    auto encode=[&](id<MTLCommandBuffer>cb,id<MTLComputePipelineState>p,int bm,int bn,bool row_first=false){
        auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];
        [ce setBuffer:a offset:0 atIndex:0];[ce setBuffer:b offset:0 atIndex:1];[ce setBuffer:c offset:0 atIndex:2];
        [ce setBytes:dims length:16 atIndex:3];
        MTLSize grid = row_first ? MTLSizeMake((M+bm-1)/bm,(N+bn-1)/bn,1) : MTLSizeMake((N+bn-1)/bn,(M+bm-1)/bm,1);
        [ce dispatchThreadgroups:grid threadsPerThreadgroup:MTLSizeMake(128,1,1)];
        [ce endEncoding];
    };
    auto sg=pipeline(d,handLibrary,@"sg_staged_gemm");
    auto mpp=pipeline(d,handLibrary,@"mpp_gemm");
    auto ad=[MPSMatrixDescriptor matrixDescriptorWithRows:M columns:K rowBytes:K*2 dataType:MPSDataTypeFloat16];
    auto bd=[MPSMatrixDescriptor matrixDescriptorWithRows:K columns:N rowBytes:N*2 dataType:MPSDataTypeFloat16];
    auto cd=[MPSMatrixDescriptor matrixDescriptorWithRows:M columns:N rowBytes:N*4 dataType:MPSDataTypeFloat32];
    auto ma=[[MPSMatrix alloc]initWithBuffer:a descriptor:ad], mb=[[MPSMatrix alloc]initWithBuffer:b descriptor:bd], mc=[[MPSMatrix alloc]initWithBuffer:c descriptor:cd];
    auto mps=[[MPSMatrixMultiplication alloc]initWithDevice:d transposeLeft:NO transposeRight:NO resultRows:M resultColumns:N interiorColumns:K alpha:1 beta:0];
    NSDictionary *conditioning=@{};
    if([protocol isEqual:@"after-SG"]){
        conditioning=timing(q,[&](id<MTLCommandBuffer>cb){encode(cb,sg,64,64);});
    }
    memset(c.contents,0xff,4ll*M*N);
    NSMutableDictionary *row=[timing(q,[&](id<MTLCommandBuffer>cb){
        if([arm isEqual:@"MPS"]) [mps encodeToCommandBuffer:cb leftMatrix:ma rightMatrix:mb resultMatrix:mc];
        else if([arm isEqual:@"MPP"]) encode(cb,mpp,64,64);
        else encode(cb,generated,BM,BN,true);
    }) mutableCopy];
    auto checked=validate(a,b,c,M,N,K);
    row[@"kind"]=@"tile_gemm_comparison";row[@"arm"]=arm;row[@"protocol"]=protocol;
    row[@"machine"]=@"Studio B, shared";row[@"M"]=@(M);row[@"N"]=@(N);row[@"K"]=@(K);
    row[@"BM"]=@(BM);row[@"BN"]=@(BN);row[@"source"]=@(argv[6]);
    row[@"conditioning"]=conditioning;row[@"validation"]=checked;
    row[@"TFLOP_s"]=@(2.0*M*N*K/[row[@"median_us"]doubleValue]/1e6);
    if(generated){row[@"pipeline_static_threadgroup_bytes"]=@(generated.staticThreadgroupMemoryLength);row[@"pipeline_max_threads"]=@(generated.maxTotalThreadsPerThreadgroup);}
    emit(row);
    return [checked[@"failures"]intValue]||[checked[@"serial_failures"]intValue] ? 4 : 0;
}}
