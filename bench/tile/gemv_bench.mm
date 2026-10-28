// Checked compiler candidates and the unchanged hand-written reference share
// fixtures, dispatch encoding, warmup, sample count, and timestamp measurement.
#include "decode_common.h"
#include "decode_reference.h"
#include <fstream>
#include <sstream>
using namespace decode;

struct Candidate { int m,k,threads,rows,unroll; std::string source; };
static void run(id<MTLDevice>d,id<MTLCommandQueue>queue,id<MTLLibrary>native,
                const Candidate&c,const std::string&directory,bool baseline) {
    Random rng; Q4 weights(c.m,c.k,rng); Vec x(c.k); for(auto&v:x)v=rng.halfval();
    auto ref=weights.mv(x);
    auto w=buffer(d,weights.bytes.size(),weights.bytes.data());
    auto xb=buffer(d,x.size()*4,x.data()),y=buffer(d,c.m*4);
    id<MTLComputePipelineState>p;
    int threads=c.threads,rows=c.rows,unroll=c.unroll;
    if(baseline) {
        rows=1; threads=c.m==8192?256:c.k==8192?64:128; unroll=c.m==8192?2:1;
        p=pipeline(d,native,@"q4_mv",rows,unroll);
    } else {
        NSError*err=nil;
        auto source=[NSString stringWithContentsOfFile:@((directory+"/"+c.source).c_str()) encoding:NSUTF8StringEncoding error:&err];
        if(!source){fprintf(stderr,"source: %s\n",err.description.UTF8String);exit(2);}
        MTLCompileOptions*o=[MTLCompileOptions new];o.languageVersion=MTLLanguageVersion3_1;
        o.mathMode=MTLMathModeSafe;o.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
        auto l=[d newLibraryWithSource:source options:o error:&err];
        if(!l){fprintf(stderr,"MSL: %s\n",err.description.UTF8String);exit(2);}
        auto fn=[l newFunctionWithName:@"tile_q4_matvec"];
        p=[d newComputePipelineStateWithFunction:fn error:&err];
        if(!p){fprintf(stderr,"pipeline: %s\n",err.description.UTF8String);exit(2);}
    }
    if(p.threadExecutionWidth!=32||threads>p.maxTotalThreadsPerThreadgroup||p.staticThreadgroupMemoryLength>d.maxThreadgroupMemoryLength)exit(3);
    auto encode=[&](id<MTLCommandBuffer>cb){
        auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];bind(ce,@[w,xb,y]);
        if(baseline){uint dim[4]={uint(c.k),uint(c.m),0,0};[ce setBytes:dim length:16 atIndex:3];}
        [ce dispatchThreadgroups:MTLSizeMake((c.m+rows*(threads/32)-1)/(rows*(threads/32)),1,1) threadsPerThreadgroup:MTLSizeMake(threads,1,1)];
        [ce endEncoding];
    };
    memset(y.contents,0xff,y.length);submit(queue,encode);
    auto validation=check((float*)y.contents,ref,.002,.0002);require(validation);
    NSMutableDictionary*r=[timing(queue,encode)mutableCopy];
    require(check((float*)y.contents,ref,.002,.0002));
    r[@"kind"]=baseline?@"native":@"tile_gemv";r[@"M"]=@(c.m);r[@"K"]=@(c.k);
    r[@"threads"]=@(threads);r[@"rows_per_simd"]=@(rows);r[@"unroll"]=@(unroll);
    r[@"source"]=baseline?@"decode_kernels.metal":@(c.source.c_str());r[@"validation"]=validation;
    r[@"static_threadgroup_bytes"]=@(p.staticThreadgroupMemoryLength);r[@"device"]=d.name;
    r[@"bytes"]=@(weights.bytes.size()+x.size()*4+c.m*4);
    r[@"GB_s"]=@([r[@"bytes"]doubleValue]/[r[@"median_us"]doubleValue]/1000);
    emit(r);
}
int main(int argc,const char**argv){@autoreleasepool{
    if(argc<3){fprintf(stderr,"usage: gemv-bench directory manifest [reverse]\n");return 2;}
    auto d=MTLCreateSystemDefaultDevice();if(!d)return 3;auto q=[d newCommandQueue];
    NSError*err=nil;auto source=[NSString stringWithContentsOfFile:@"bench/tile/decode_kernels.metal" encoding:NSUTF8StringEncoding error:&err];
    if(!source)return 2;auto native=library(d,source);
    std::ifstream in(argv[2]);if(!in)return 2;std::vector<Candidate>cases;Candidate c;
    while(in>>c.m>>c.k>>c.threads>>c.rows>>c.unroll>>c.source)cases.push_back(c);
    if(argc>3)std::reverse(cases.begin(),cases.end());
    int previous_m=0,previous_k=0;
    for(const auto&candidate:cases)@autoreleasepool{
        if(candidate.m!=previous_m||candidate.k!=previous_k){
            if(argc<=3)run(d,q,native,candidate,argv[1],true);
            previous_m=candidate.m;previous_k=candidate.k;
        }
        run(d,q,native,candidate,argv[1],false);
        if(argc>3)run(d,q,native,candidate,argv[1],true);
    }
}}
