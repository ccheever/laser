// @ref LLP 0010#575-the-bar — SUM of sixteen independent bench graphs, NOT a stack.
#include "decode_common.h"
#include "decode_reference.h"
#include <ggml.h>
#include <ggml-alloc.h>
#include <ggml-backend.h>
#include <ggml-metal.h>
#include <fstream>
#include <memory>
using namespace decode;
extern "C" void*tc_install();extern "C" void tc_begin(void*);extern "C" int tc_end(void*,double*);extern "C" void tc_uninstall(void*);
static void put(ggml_tensor*t,const std::string&path){std::ifstream f(path,std::ios::binary|std::ios::ate);auto bytes=ggml_nbytes(t);if(!f||f.tellg()!=std::streamoff(bytes))throw std::runtime_error("input size: "+path);std::vector<char>data(bytes);f.seekg(0);f.read(data.data(),bytes);ggml_backend_tensor_set(t,data.data(),0,bytes);}
static Vec get(ggml_tensor*t){Vec a(ggml_nelements(t));ggml_backend_tensor_get(t,a.data(),0,a.size()*4);return a;}
struct Bank{
    ggml_context*ctx;ggml_backend_buffer_t allocation;ggml_cgraph*graph;ggml_tensor*out,*kc,*vc;
    std::vector<std::pair<std::string,ggml_tensor*>>stages;std::string dir;
    Bank(ggml_backend_t backend,std::string directory,int layer):dir(directory){
        ctx=ggml_init({ggml_tensor_overhead()*256+ggml_graph_overhead_custom(256,false),nullptr,true});
        auto x=ggml_new_tensor_2d(ctx,GGML_TYPE_F32,H,1),g1=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,H),g2=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,H);
        auto wq=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,H),wk=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,512),wv=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,512);
        auto wo=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,H),wg=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,F),wu=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,F),wd=ggml_new_tensor_2d(ctx,layer<2?GGML_TYPE_Q4_1:GGML_TYPE_Q4_0,F,H);
        kc=ggml_new_tensor_3d(ctx,GGML_TYPE_F16,D,L,KH);vc=ggml_new_tensor_3d(ctx,GGML_TYPE_F16,D,L,KH);
        auto pos=ggml_new_tensor_1d(ctx,GGML_TYPE_I32,1),factors=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,32);
        auto n1=ggml_mul(ctx,ggml_rms_norm(ctx,x,EPS),g1);auto q=ggml_mul_mat(ctx,wq,n1),k=ggml_mul_mat(ctx,wk,n1),v=ggml_mul_mat(ctx,wv,n1);
        auto rotary=[&](ggml_tensor*t,int heads){return ggml_rope_ext(ctx,ggml_reshape_3d(ctx,t,D,heads,1),pos,factors,D,GGML_ROPE_TYPE_NEOX,L,500000,1,0,1,32,1);};
        auto qr=rotary(q,QH),kr=rotary(k,KH);
        auto kdst=ggml_view_3d(ctx,kc,D,1,KH,kc->nb[1],kc->nb[2],POS*D*2),vdst=ggml_view_3d(ctx,vc,D,1,KH,vc->nb[1],vc->nb[2],POS*D*2);
        auto kcopy=ggml_cpy(ctx,ggml_reshape_3d(ctx,kr,D,1,KH),kdst),vcopy=ggml_cpy(ctx,ggml_reshape_3d(ctx,v,D,1,KH),vdst);
        auto qa=ggml_permute(ctx,ggml_reshape_4d(ctx,qr,D,QH,1,1),0,2,1,3);
        auto attention=ggml_flash_attn_ext(ctx,qa,kc,vc,nullptr,.125f,0,0);ggml_flash_attn_ext_set_prec(attention,GGML_PREC_F32);
        auto att=ggml_reshape_2d(ctx,attention,H,1);auto res=ggml_add(ctx,ggml_mul_mat(ctx,wo,att),x);
        auto n2=ggml_mul(ctx,ggml_rms_norm(ctx,res,EPS),g2),gate=ggml_mul_mat(ctx,wg,n2),up=ggml_mul_mat(ctx,wu,n2);
        auto ff=ggml_mul(ctx,ggml_silu(ctx,gate),up);out=ggml_add(ctx,ggml_mul_mat(ctx,wd,ff),res);ggml_set_output(out);
        graph=ggml_new_graph_custom(ctx,256,false);ggml_build_forward_expand(graph,kcopy);ggml_build_forward_expand(graph,vcopy);ggml_build_forward_expand(graph,out);
        for(int i=0;i<ggml_graph_n_nodes(graph);i++)if(!ggml_backend_supports_op(backend,ggml_graph_node(graph,i)))throw std::runtime_error("unsupported graph op");
        allocation=ggml_backend_alloc_ctx_tensors(ctx,backend);if(!allocation)throw std::runtime_error("allocation");
        put(x,dir+"/x.f32");put(g1,dir+"/g1.f32");put(g2,dir+"/g2.f32");put(kc,dir+"/kc.f16");put(vc,dir+"/vc.f16");put(factors,dir+"/rope-factors.f32");
        int position=1023;ggml_backend_tensor_set(pos,&position,0,4);
        for(auto group:std::vector<std::pair<std::string,std::vector<ggml_tensor*>>>{{"qkv",{wq,wk,wv}},{"o",{wo}},{"gu",{wg,wu}},{"down",{wd}}}){
            std::ifstream f(dir+"/"+group.first+".q4",std::ios::binary);for(auto*t:group.second){std::vector<char>data(ggml_nbytes(t));f.read(data.data(),data.size());if(!f)throw std::runtime_error("weight read");ggml_backend_tensor_set(t,data.data(),0,data.size());}if(f.peek()!=EOF)throw std::runtime_error("weight trailing bytes");}
        stages={{"norm1",n1},{"q",qr},{"attn",att},{"resid",res},{"norm2",n2},{"ff",ff},{"out",out}};
    }
    void validate(int layer){
        NSMutableDictionary*validation=[NSMutableDictionary new];
        for(auto item:stages){auto a=get(item.second);write(dir+"/llama-"+item.first+".f32",a);
            auto file=dir+(item.first=="out"?"/model-out.f32":"/gold-"+item.first+".f32");std::ifstream f(file,std::ios::binary);
            if(f){Vec ref(a.size());f.read(reinterpret_cast<char*>(ref.data()),ref.size()*4);if(!f||f.peek()!=EOF)throw std::runtime_error("reference size");auto r=check(a.data(),ref);require(r);validation[@(item.first.c_str())]=r;}}
        int prefix=0;for(auto item:std::vector<std::pair<std::string,ggml_tensor*>>{{"kc",kc},{"vc",vc}}){std::vector<uint16_t>a(8*1024*64),b(a.size());ggml_backend_tensor_get(item.second,a.data(),0,a.size()*2);std::ifstream f(dir+"/"+item.first+".f16",std::ios::binary);f.read(reinterpret_cast<char*>(b.data()),b.size()*2);for(int h=0;h<8;h++)for(int t=0;t<1023;t++)for(int j=0;j<64;j++)prefix+=a[(h*1024+t)*64+j]!=b[(h*1024+t)*64+j];}
        if(prefix)throw std::runtime_error("cache prefix changed");emit(@{@"kind":@"llama_bench_validation",@"layer":@(layer),@"validation":validation,@"prefix_bit_differences":@(prefix)});
    }
    ~Bank(){ggml_backend_buffer_free(allocation);ggml_free(ctx);}
};
int main(int argc,char**argv){@autoreleasepool{try{
    if(argc!=2)return 1;auto backend=ggml_backend_metal_init();if(!backend)return 2;
    std::vector<std::unique_ptr<Bank>>banks;for(int i=0;i<16;i++)banks.emplace_back(new Bank(backend,std::string(argv[1])+"/"+std::to_string(i),i));
    auto timer=tc_install();std::vector<std::vector<double>>byLayer;std::vector<int>counts;std::vector<double>sums;
    auto run=[&](){double gpu=0,host=0,sum=0;int buffers=0;std::vector<double>layers;
        for(auto&b:banks){tc_begin(timer);auto start=std::chrono::steady_clock::now();if(ggml_backend_graph_compute(backend,b->graph)!=GGML_STATUS_SUCCESS)exit(3);ggml_backend_synchronize(backend);
            host+=std::chrono::duration<double,std::micro>(std::chrono::steady_clock::now()-start).count();double times[2];int count=tc_end(timer,times);if(count<=0)exit(4);gpu+=times[1]*1e6;sum+=times[0]*1e6;buffers+=count;layers.push_back(times[1]*1e6);}
        byLayer.push_back(layers);counts.push_back(buffers);sums.push_back(sum);return Span{gpu,host};};
    auto result=[measure(run)mutableCopy];NSMutableArray*layers=[NSMutableArray new],*c=[NSMutableArray new],*s=[NSMutableArray new];
    for(size_t i=byLayer.size()-25;i<byLayer.size();i++){NSMutableArray*row=[NSMutableArray new];for(double v:byLayer[i])[row addObject:@(v)];[layers addObject:row];[c addObject:@(counts[i])];[s addObject:@(sums[i])];}
    result[@"kind"]=@"llama_sum_bench_graphs";result[@"layer_samples_us"]=layers;result[@"command_buffer_counts"]=c;result[@"device_sum_samples_us"]=s;
    result[@"meaning"]=@"measured sum of sixteen distinct, teacher-forced independent graphs; no norm/head";emit(result);
    for(int i=0;i<16;i++)banks[i]->validate(i);tc_uninstall(timer);banks.clear();ggml_backend_free(backend);return 0;
}catch(const std::exception&e){fprintf(stderr,"bench: %s\n",e.what());return 9;}}}
