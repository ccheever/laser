// M=512 branch of decode_llama; reuses its pinned GGML backend and timestamp hook.
#pragma once
#include "prefill_reference.h"
#include <dlfcn.h>
static int run_prefill(){
    constexpr int M=512,H=2048,F=8192;
    prefill::Fixture f;
    auto backend=ggml_backend_metal_init();if(!backend)return 2;
    auto ctx=ggml_init({ggml_tensor_overhead()*256+ggml_graph_overhead_custom(256,false),nullptr,true});
    auto x=ggml_new_tensor_2d(ctx,GGML_TYPE_F32,H,M),g1=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,H),g2=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,H);
    auto wq=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,H),wk=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,512),wv=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,512);
    auto wo=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,H),wg=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,F),wu=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,H,F),wd=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,F,H);
    auto kc=ggml_new_tensor_3d(ctx,GGML_TYPE_F16,64,M,8),vc=ggml_new_tensor_3d(ctx,GGML_TYPE_F16,64,M,8),pos=ggml_new_tensor_1d(ctx,GGML_TYPE_I32,M);
    auto mask=ggml_new_tensor_2d(ctx,GGML_TYPE_F16,M,M);
    auto n1=ggml_mul(ctx,ggml_rms_norm(ctx,x,1e-5f),g1);
    auto q=ggml_mul_mat(ctx,wq,n1),k=ggml_mul_mat(ctx,wk,n1),v=ggml_mul_mat(ctx,wv,n1);
    auto rotary=[&](ggml_tensor*t,int heads){return ggml_rope_ext(ctx,ggml_reshape_3d(ctx,t,64,heads,M),pos,nullptr,64,GGML_ROPE_TYPE_NEOX,M,10000,1,0,1,32,1);};
    auto qr=rotary(q,32),kr=rotary(k,8);
    auto kcopy=ggml_cpy(ctx,ggml_permute(ctx,ggml_reshape_4d(ctx,kr,64,8,M,1),0,2,1,3),kc);
    auto vcopy=ggml_cpy(ctx,ggml_permute(ctx,ggml_reshape_4d(ctx,v,64,8,M,1),0,2,1,3),vc);
    auto qa=ggml_permute(ctx,ggml_reshape_4d(ctx,qr,64,32,M,1),0,2,1,3);
    auto attention=ggml_flash_attn_ext(ctx,qa,kc,vc,mask,.125f,0,0);ggml_flash_attn_ext_set_prec(attention,GGML_PREC_F32);
    auto att=ggml_reshape_2d(ctx,attention,H,M),res=ggml_add(ctx,ggml_mul_mat(ctx,wo,att),x);
    auto n2=ggml_mul(ctx,ggml_rms_norm(ctx,res,1e-5f),g2),gate=ggml_mul_mat(ctx,wg,n2),up=ggml_mul_mat(ctx,wu,n2);
    auto ff=ggml_mul(ctx,ggml_silu(ctx,gate),up),out=ggml_add(ctx,ggml_mul_mat(ctx,wd,ff),res);ggml_set_output(out);
    auto graph=ggml_new_graph_custom(ctx,256,false);ggml_build_forward_expand(graph,kcopy);ggml_build_forward_expand(graph,vcopy);ggml_build_forward_expand(graph,out);
    for(int i=0;i<ggml_graph_n_nodes(graph);i++)if(!ggml_backend_supports_op(backend,ggml_graph_node(graph,i))){emit(@{@"kind":@"prefill_llama_unsupported",@"op":@(ggml_op_name(ggml_graph_node(graph,i)->op))});return 7;}
    auto allocation=ggml_backend_alloc_ctx_tensors(ctx,backend);if(!allocation)return 3;
    for(auto item:std::vector<std::pair<ggml_tensor*,const Vec*>>{{x,&f.x},{g1,&f.base.g1},{g2,&f.base.g2}})ggml_backend_tensor_set(item.first,item.second->data(),0,item.second->size()*4);
    ggml_backend_tensor_set(wq,f.base.qkv.bytes.data(),0,ggml_nbytes(wq));ggml_backend_tensor_set(wk,f.base.qkv.bytes.data()+ggml_nbytes(wq),0,ggml_nbytes(wk));ggml_backend_tensor_set(wv,f.base.qkv.bytes.data()+ggml_nbytes(wq)+ggml_nbytes(wk),0,ggml_nbytes(wv));
    ggml_backend_tensor_set(wo,f.base.o.bytes.data(),0,ggml_nbytes(wo));ggml_backend_tensor_set(wg,f.base.gu.bytes.data(),0,ggml_nbytes(wg));ggml_backend_tensor_set(wu,f.base.gu.bytes.data()+ggml_nbytes(wg),0,ggml_nbytes(wu));ggml_backend_tensor_set(wd,f.base.down.bytes.data(),0,ggml_nbytes(wd));
    std::vector<int>positions(M);std::vector<__fp16>maskv(M*M),empty(8*M*64,(__fp16)NAN);for(int t=0;t<M;t++){positions[t]=t;for(int j=0;j<M;j++)maskv[t*M+j]=(__fp16)(j<=t?0:-INFINITY);}
    ggml_backend_tensor_set(kc,empty.data(),0,empty.size()*2);ggml_backend_tensor_set(vc,empty.data(),0,empty.size()*2);ggml_backend_tensor_set(mask,maskv.data(),0,maskv.size()*2);ggml_backend_tensor_set(pos,positions.data(),0,M*4);
    auto timer=tc_install();std::vector<int>counts;std::vector<double>sums;
    auto run=[&](){tc_begin(timer);auto start=std::chrono::steady_clock::now();auto status=ggml_backend_graph_compute(backend,graph);ggml_backend_synchronize(backend);auto stop=std::chrono::steady_clock::now();if(status!=GGML_STATUS_SUCCESS)exit(3);double times[2];int count=tc_end(timer,times);if(count<=0)exit(4);counts.push_back(count);sums.push_back(times[0]*1e6);return Span{times[1]*1e6,std::chrono::duration<double,std::micro>(stop-start).count()};};
    run();
    if(const char*path=getenv("LASER_TILE_CONDITIONER")){auto lib=dlopen(path,RTLD_NOW);if(!lib){fprintf(stderr,"%s\n",dlerror());return 2;}auto condition=(void(*)(const char*))dlsym(lib,"tc_prefill_condition");if(!condition||!getenv("LASER_TILE_CONDITION_SOURCE"))return 2;condition(getenv("LASER_TILE_CONDITION_SOURCE"));}
    NSMutableDictionary*result=[measure(run)mutableCopy];NSMutableDictionary*valid=[NSMutableDictionary new];
    for(auto item:std::vector<std::pair<std::string,ggml_tensor*>>{{"norm1",n1},{"q",qr},{"attn",att},{"resid",res},{"norm2",n2},{"ff",ff},{"out",out}}){auto values=get(item.second),ref=prefill::read<float>("bench/tile/.build/prefill-fixture/gold-"+item.first+".f32");auto checked=decode::check(values.data(),ref,.02,.01);valid[@(item.first.c_str())]=checked;decode::require(checked);}
    for(auto item:std::vector<std::pair<std::string,ggml_tensor*>>{{"kc",kc},{"vc",vc}}){std::vector<__fp16>a(8*M*64);ggml_backend_tensor_get(item.second,a.data(),0,a.size()*2);auto ref=prefill::read<__fp16>("bench/tile/.build/prefill-fixture/gold-"+item.first+".f16");auto af=prefill::floats(a),rf=prefill::floats(ref);auto checked=decode::check(af.data(),rf,.02,.01);valid[@(item.first.c_str())]=checked;decode::require(checked);}
    NSMutableArray*c=[NSMutableArray new],*ds=[NSMutableArray new];for(size_t i=counts.size()-25;i<counts.size();i++){[c addObject:@(counts[i])];[ds addObject:@(sums[i])];}
    result[@"kind"]=@"llama_prefill_layer";result[@"M"]=@512;result[@"tag"]=@"b7999";result[@"sha"]=@"0c1f39a9ae68d502bc73b2901e6985ae9f4557a1";result[@"validation"]=valid;result[@"command_buffer_counts"]=c;result[@"device_sum_samples_us"]=ds;result[@"graph_nodes"]=@(ggml_graph_n_nodes(graph));emit(result);
    tc_uninstall(timer);ggml_backend_buffer_free(allocation);ggml_free(ctx);ggml_backend_free(backend);return 0;
}
