// @ref LLP 0010#576-build-plan — checked TC4 attention versus its hand-written bar.
#include "decode_common.h"
#include "decode_reference.h"
using namespace decode;

static std::vector<uint8_t> read_bytes(const std::string& path) {
    std::ifstream in(path,std::ios::binary);
    if(!in){fprintf(stderr,"read %s failed\n",path.c_str());exit(7);}
    return std::vector<uint8_t>(std::istreambuf_iterator<char>(in),{});
}
template<class T>static std::vector<T> read_vector(const std::string&path,size_t count) {
    auto bytes=read_bytes(path);if(bytes.size()!=count*sizeof(T)){fprintf(stderr,"bad binding size %s\n",path.c_str());exit(7);}
    std::vector<T>v(count);memcpy(v.data(),bytes.data(),bytes.size());return v;
}
static id<MTLLibrary> compile(id<MTLDevice>d,const std::string&path,MTLLanguageVersion version) {
    auto bytes=read_bytes(path);NSString*source=[[NSString alloc]initWithBytes:bytes.data() length:bytes.size() encoding:NSUTF8StringEncoding];
    MTLCompileOptions*opts=[MTLCompileOptions new];opts.languageVersion=version;opts.mathMode=MTLMathModeSafe;
    opts.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
    NSError*error=nil;auto lib=[d newLibraryWithSource:source options:opts error:&error];
    if(!lib){fprintf(stderr,"compile: %s\n",error.description.UTF8String);exit(2);}return lib;
}
static NSDictionary*agreement(const float*got,const Vec&gold,const std::vector<double>&bounds) {
    double worst=0,fraction=0;int failures=0;
    for(size_t i=0;i<gold.size();i++){
        double e=std::abs(double(got[i])-gold[i]);worst=std::max(worst,e);fraction=std::max(fraction,e/bounds[i/64]);
        if(!std::isfinite(got[i])||!std::isfinite(gold[i])||e>bounds[i/64])failures++;
    }
    return @{@"checked_elements":@(gold.size()),@"failures":@(failures),@"max_abs_error":@(worst),@"max_envelope_fraction":@(fraction)};
}
int main(int argc,const char**argv) {@autoreleasepool {
    if(argc!=3){fprintf(stderr,"usage: tile-attn-bench EXPORT_DIRECTORY validate|generated|handwritten\n");return 1;}
    std::string dir=argv[1],mode=argv[2];if(mode!="validate"&&mode!="generated"&&mode!="handwritten")return 1;
    int len,splits,threads;size_t record_bytes;std::ifstream schedule(dir+"/schedule.txt");schedule>>len>>splits>>threads>>record_bytes;
    if(!schedule||len!=1024||splits!=8||threads!=256||record_bytes!=32*size_t(splits)*66*4)return 1;
    id<MTLDevice>d=MTLCreateSystemDefaultDevice();if(!d)return 2;auto queue=[d newCommandQueue];
    auto splitlib=compile(d,dir+"/split.metal",MTLLanguageVersion4_0);
    auto combinelib=compile(d,dir+"/combine.metal",MTLLanguageVersion4_0);
    auto handlib=compile(d,"bench/tile/decode_kernels.metal",MTLLanguageVersion4_0);
    auto gs=pipeline(d,splitlib,@"tile_decode_attention_split"),gc=pipeline(d,combinelib,@"tile_decode_attention_combine");
    auto hs=pipeline(d,handlib,@"attn_split"),hc=pipeline(d,handlib,@"attn_combine");
    for(id<MTLComputePipelineState> p in @[gs,gc,hs,hc])if(p.threadExecutionWidth!=32||p.maxTotalThreadsPerThreadgroup<256||p.staticThreadgroupMemoryLength>d.maxThreadgroupMemoryLength)return 2;
    emit(@{@"kind":@"environment",@"device":d.name,@"os":NSProcessInfo.processInfo.operatingSystemVersionString,
        @"generated_msl":@"4.0",@"handwritten_msl":@"4.0",@"math":@"safe; precise floating functions",@"splits":@(splits),@"threads":@(threads),
        @"record_bytes":@(record_bytes),@"generated_threadgroup_bytes":@(gs.staticThreadgroupMemoryLength),@"handwritten_threadgroup_bytes":@(hs.staticThreadgroupMemoryLength),@"unofficial":@YES});
    for(std::string kind:{"uniform","peaked","signed"}) {
        auto q=read_vector<float>(dir+"/"+kind+"-q.bin",2048);
        auto k=read_vector<__fp16>(dir+"/"+kind+"-kc.bin",8*1024*64),v=read_vector<__fp16>(dir+"/"+kind+"-vc.bin",8*1024*64);
        auto gold=read_vector<float>(dir+"/"+kind+"-gold.bin",2048),cpu=attention_reference(q,k,v);
        if(memcmp(gold.data(),cpu.data(),2048*4)){fprintf(stderr,"Rust and decode_reference.h differ on %s\n",kind.c_str());return 5;}
        std::vector<double>bounds(32);std::ifstream bf(dir+"/"+kind+"-envelope.txt");for(auto&b:bounds){bf>>b;if(!bf||!std::isfinite(b)||b<=0)return 5;}
        auto qb=buffer(d,q.size()*4,q.data()),kb=buffer(d,k.size()*2,k.data()),vb=buffer(d,v.size()*2,v.data());
        auto records=buffer(d,record_bytes),out=buffer(d,2048*4);
        auto encode=[&](bool generated,id<MTLCommandBuffer>cb){
            auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:generated?gs:hs];bind(ce,@[qb,kb,vb,records]);uint count=splits;
            if(!generated)[ce setBytes:&count length:4 atIndex:4];
            [ce dispatchThreadgroups:MTLSizeMake(32,splits,1) threadsPerThreadgroup:MTLSizeMake(threads,1,1)];
            [ce memoryBarrierWithScope:MTLBarrierScopeBuffers];[ce setComputePipelineState:generated?gc:hc];bind(ce,@[records,out]);
            if(generated)[ce dispatchThreadgroups:MTLSizeMake(32,1,1) threadsPerThreadgroup:MTLSizeMake(64,1,1)];
            else{[ce setBytes:&count length:4 atIndex:2];[ce dispatchThreads:MTLSizeMake(2048,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];}
            [ce endEncoding];
        };
        for(bool generated:{true,false}){
            memset(records.contents,0xff,records.length);memset(out.contents,0xff,out.length);
            submit(queue,[&](id<MTLCommandBuffer>cb){encode(generated,cb);});
            auto check=agreement((float*)out.contents,gold,bounds);require(check);
            emit(@{@"kind":@"validation",@"corpus":@(kind.c_str()),@"arm":generated?@"generated":@"handwritten",@"rust_cpp_reference":@"bit-exact, 2048 outputs",@"comparison":check});
        }
        if(mode!="validate"&&kind=="signed"){
            bool generated=mode=="generated";
            NSMutableDictionary*row=[timing(queue,[&](id<MTLCommandBuffer>cb){encode(generated,cb);},2)mutableCopy];
            row[@"kind"]=@"attention_timing";row[@"arm"]=@(mode.c_str());row[@"corpus"]=@"signed";row[@"context"]=@1024;
            auto check=agreement((float*)out.contents,gold,bounds);require(check);row[@"validation_after"]=check;emit(row);
        }
    }
    return 0;
}}
