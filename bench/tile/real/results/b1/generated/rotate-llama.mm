// @ref LLP 0010#575-the-bar — pinned GGML single-layer graph, no model loader.
#include "decode_common.h"
#include "real_fixture.h"
#include <ggml.h>
#include <ggml-alloc.h>
#include <ggml-backend.h>
#include <ggml-metal.h>
using namespace decode;
extern "C" void*tc_install();
extern "C" void tc_begin(void*);
extern "C" int tc_end(void*,double*);
extern "C" void tc_uninstall(void*);

static Vec get(ggml_tensor*t){Vec x(ggml_nelements(t));ggml_backend_tensor_get(t,x.data(),0,x.size()*4);return x;}
#include <memory>

struct Bank {
    Fixture f;
    ggml_context *ctx;
    ggml_backend_buffer_t allocation;
    ggml_cgraph *graph;
    ggml_tensor *n1,*qr,*att,*res,*n2,*ff,*out,*kc,*vc;
    std::string realdir;
    Bank(ggml_backend_t backend, std::string realdir): realdir(realdir) {
    real_layer::load(f,realdir);real_layer::reference(f,real_layer::trig(realdir));
    auto ctx=ggml_init({ggml_tensor_overhead()*256+ggml_graph_overhead_custom(256,false),nullptr,true});
    auto factors=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,32);auto x=ggml_new_tensor_2d(ctx,GGML_TYPE_F32,H,1),g1=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,H),g2=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,H);
    auto wq=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,H),wk=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,512),wv=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,512);
    auto wo=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,H),wg=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,F),wu=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,F),wd=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,F,H);
    auto kc=ggml_new_tensor_3d(ctx,GGML_TYPE_F16,D,L,KH),vc=ggml_new_tensor_3d(ctx,GGML_TYPE_F16,D,L,KH);auto pos=ggml_new_tensor_1d(ctx,GGML_TYPE_I32,1);
    auto n1=ggml_mul(ctx,ggml_rms_norm(ctx,x,EPS),g1);
    auto q=ggml_mul_mat(ctx,wq,n1),k=ggml_mul_mat(ctx,wk,n1),v=ggml_mul_mat(ctx,wv,n1);
    auto rotary=[&](ggml_tensor*t,int heads){return ggml_rope_ext(ctx,ggml_reshape_3d(ctx,t,D,heads,1),pos,factors,D,GGML_ROPE_TYPE_NEOX,L,500000,1,0,1,32,1);};
    auto qr=rotary(q,QH),kr=rotary(k,KH);
    // Explicit ordered graph roots for the two in-place KV appends, as in llama.cpp.
    auto kdst=ggml_view_3d(ctx,kc,D,1,KH,kc->nb[1],kc->nb[2],POS*D*2);
    auto vdst=ggml_view_3d(ctx,vc,D,1,KH,vc->nb[1],vc->nb[2],POS*D*2);
    auto kcopy=ggml_cpy(ctx,ggml_reshape_3d(ctx,kr,D,1,KH),kdst);
    auto vcopy=ggml_cpy(ctx,ggml_reshape_3d(ctx,v,D,1,KH),vdst);
    auto qa=ggml_permute(ctx,ggml_reshape_4d(ctx,qr,D,QH,1,1),0,2,1,3);
    auto attention=ggml_flash_attn_ext(ctx,qa,kc,vc,nullptr,.125f,0,0);ggml_flash_attn_ext_set_prec(attention,GGML_PREC_F32);
    auto att=ggml_reshape_2d(ctx,attention,H,1);auto res=ggml_add(ctx,ggml_mul_mat(ctx,wo,att),x);
    auto n2=ggml_mul(ctx,ggml_rms_norm(ctx,res,EPS),g2);auto gate=ggml_mul_mat(ctx,wg,n2),up=ggml_mul_mat(ctx,wu,n2);
    auto ff=ggml_mul(ctx,ggml_silu(ctx,gate),up);auto out=ggml_add(ctx,ggml_mul_mat(ctx,wd,ff),res);ggml_set_output(out);
    auto graph=ggml_new_graph_custom(ctx,256,false);ggml_build_forward_expand(graph,kcopy);ggml_build_forward_expand(graph,vcopy);ggml_build_forward_expand(graph,out);
    for(int i=0;i<ggml_graph_n_nodes(graph);i++)if(!ggml_backend_supports_op(backend,ggml_graph_node(graph,i))){
        emit(@{@"kind":@"llama_unsupported",@"op":@(ggml_op_name(ggml_graph_node(graph,i)->op))});exit(7);
    }
    auto allocation=ggml_backend_alloc_ctx_tensors(ctx,backend);if(!allocation)exit(3);
    for(auto item:std::vector<std::pair<ggml_tensor*,const Vec*>>{{x,&f.x},{g1,&f.g1},{g2,&f.g2}})ggml_backend_tensor_set(item.first,item.second->data(),0,item.second->size()*4);
    ggml_backend_tensor_set(wq,f.qkv.bytes.data(),0,ggml_nbytes(wq));ggml_backend_tensor_set(wk,f.qkv.bytes.data()+ggml_nbytes(wq),0,ggml_nbytes(wk));ggml_backend_tensor_set(wv,f.qkv.bytes.data()+ggml_nbytes(wq)+ggml_nbytes(wk),0,ggml_nbytes(wv));
    ggml_backend_tensor_set(wo,f.o.bytes.data(),0,ggml_nbytes(wo));ggml_backend_tensor_set(wg,f.gu.bytes.data(),0,ggml_nbytes(wg));ggml_backend_tensor_set(wu,f.gu.bytes.data()+ggml_nbytes(wg),0,ggml_nbytes(wu));ggml_backend_tensor_set(wd,f.down.bytes.data(),0,ggml_nbytes(wd));
    ggml_backend_tensor_set(kc,f.kc.data(),0,f.kc.size()*2);ggml_backend_tensor_set(vc,f.vc.data(),0,f.vc.size()*2);int position=POS;ggml_backend_tensor_set(pos,&position,0,4);
    Vec freqs(32);real_layer::read_into(realdir+"/rope-factors.f32",freqs);ggml_backend_tensor_set(factors,freqs.data(),0,128);
        this->ctx=ctx;
        this->allocation=allocation;
        this->graph=graph;
        this->n1=n1;
        this->qr=qr;
        this->att=att;
        this->res=res;
        this->n2=n2;
        this->ff=ff;
        this->out=out;
        this->kc=kc;
        this->vc=vc;
    }
    void validate() {
    NSMutableDictionary*valid=[NSMutableDictionary new];
    for(auto item:std::vector<std::pair<std::string,ggml_tensor*>>{{"norm1",n1},{"q",qr},{"attn",att},{"resid",res},{"norm2",n2},{"ff",ff},{"out",out}}){auto values=get(item.second);write(realdir+"/llama-"+item.first+".f32",values);auto check_result=check(values.data(),f.gold.at(item.first));valid[@(item.first.c_str())]=check_result;require(check_result);}
    std::vector<__fp16>keys(f.kc.size()),vals(f.vc.size());ggml_backend_tensor_get(kc,keys.data(),0,keys.size()*2);ggml_backend_tensor_get(vc,vals.data(),0,vals.size()*2);
    int prefix=0,append=0;double worst=0;
    for(int h=0;h<KH;h++)for(int t=0;t<L;t++)for(int j=0;j<D;j++){int i=(h*L+t)*D+j;if(t!=POS){if(keys[i]!=f.kc[i]||vals[i]!=f.vc[i])prefix++;}else{float kref=float((__fp16)f.gold.at("k")[h*D+j]),vref=float((__fp16)f.gold.at("v")[h*D+j]);double e=std::max(std::abs(float(keys[i])-kref),std::abs(float(vals[i])-vref));worst=std::max(worst,e);if(!std::isfinite(float(keys[i]))||!std::isfinite(float(vals[i]))||e>.002+.0005*std::max(std::abs(kref),std::abs(vref)))append++;}}
    valid[@"cache"]=@{@"checked_elements":@(keys.size()*2),@"unchanged_prefix_failures":@(prefix),@"append_failures":@(append),@"max_append_abs_error":@(worst)};
    if(prefix||append){emit(@{@"kind":@"llama_validation_failure",@"validation":valid});exit(5);}

        emit(@{@"kind":@"llama_bank_validation",@"fixture":@(realdir.c_str()),@"validation":valid});
    }
    ~Bank(){ggml_backend_buffer_free(allocation);ggml_free(ctx);}
};
int main(int argc,char **argv){@autoreleasepool{
    if(argc!=3)return 1;
    auto backend=ggml_backend_metal_init();if(!backend)return 2;
    std::vector<std::unique_ptr<Bank>> banks;
    int count=std::string(argv[2])=="rotating"?14:1;
    for(int i=0;i<count;i++)banks.emplace_back(new Bank(backend,std::string(argv[1])+"/"+std::to_string(i+2)));
    auto timer=tc_install();std::vector<int>counts;std::vector<double>sums;
    int next=0;NSMutableArray*layers=[NSMutableArray new];
    auto run=[&](){
        int index=next++%count;auto &b=*banks[index];
        tc_begin(timer);auto start=std::chrono::steady_clock::now();
        auto status=ggml_backend_graph_compute(backend,b.graph);ggml_backend_synchronize(backend);
        auto stop=std::chrono::steady_clock::now();if(status!=GGML_STATUS_SUCCESS)exit(3);
        double times[2];int n=tc_end(timer,times);if(n<=0)exit(4);
        counts.push_back(n);sums.push_back(times[0]*1e6);[layers addObject:@(index+2)];
        return Span{times[1]*1e6,std::chrono::duration<double,std::micro>(stop-start).count()};
    };
    auto start=std::chrono::steady_clock::now();int warm=0;
    do{@autoreleasepool{run();}warm++;}while(warm<5||std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count()<.25||next%count);
    counts.clear();sums.clear();[layers removeAllObjects];next=0;
    NSMutableArray*gpu=[NSMutableArray new],*host=[NSMutableArray new];
    auto before=load();
    for(int i=0;i<28;i++){@autoreleasepool{auto r=run();[gpu addObject:@(r.gpu)];[host addObject:@(r.host)];}}
    NSMutableArray*c=[NSMutableArray new],*ds=[NSMutableArray new];
    for(size_t i=0;i<counts.size();i++){[c addObject:@(counts[i])];[ds addObject:@(sums[i])];}
    emit(@{@"kind":@"llama_layer",@"samples_us":gpu,@"host_samples_us":host,
           @"device_sum_samples_us":ds,@"command_buffer_counts":c,@"sample_layers":layers,
           @"warmup":@(warm),@"runs":@28,@"warmup_min_seconds":@.25,
           @"activation_dtype":@"fp32; fp16 KV",@"weight_dtype":@"Q4_0",
           @"load_before":before,@"load_after":load(),@"unofficial":@YES});
    for(auto &b:banks)b->validate();
    banks.clear();tc_uninstall(timer);ggml_backend_free(backend);
}}
