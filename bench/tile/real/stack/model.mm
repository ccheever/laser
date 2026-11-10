// @ref LLP 0010#575-the-bar — external oracle and real-model timing, never a bench graph.
#include "decode_common.h"
#include <llama.h>
#include <ggml.h>
#include <ggml-backend.h>
#include <fstream>
extern "C" void*tc_install();
extern "C" void tc_begin(void*);
extern "C" int tc_end(void*,double*);
extern "C" void tc_uninstall(void*);
struct Capture {std::string directory,phase;};
static bool callback(ggml_tensor*t,bool ask,void*opaque){
    std::string name(t->name);
    bool wanted=name=="embd"||name=="result_norm"||name.rfind("l_out-",0)==0||
        (name.rfind("Kcur-",0)==0&&t->op==GGML_OP_ROPE)||name.rfind("Vcur-",0)==0;
    if(ask)return wanted;if(!wanted)return true;
    if(t->type!=GGML_TYPE_F32||!ggml_is_contiguous(t))std::abort();
    auto&c=*static_cast<Capture*>(opaque);std::vector<float>data(ggml_nelements(t));
    ggml_backend_tensor_get(t,data.data(),0,data.size()*4);
    std::ofstream out(c.directory+"/"+c.phase+"-"+name+".f32",std::ios::binary);
    out.write(reinterpret_cast<char*>(data.data()),data.size()*4);
    printf("%s %s %s %lld\n",c.phase.c_str(),name.c_str(),ggml_op_name(t->op),(long long)data.size());
    return bool(out);
}
int main(int argc,char**argv){@autoreleasepool{
    if(argc!=5)return 1;bool capture_mode=std::string(argv[4])=="capture";
    llama_backend_init();auto mp=llama_model_default_params();mp.n_gpu_layers=99;
    auto*model=llama_model_load_from_file(argv[1],mp);if(!model)return 2;
    std::ifstream input(argv[2]);std::string prompt((std::istreambuf_iterator<char>(input)),{});
    auto*vocab=llama_model_get_vocab(model);std::vector<llama_token>tokens(prompt.size()+16);
    int n=llama_tokenize(vocab,prompt.data(),prompt.size(),tokens.data(),tokens.size(),true,false);
    if(n<1024)return 3;tokens.resize(1024);
    if(capture_mode){std::ofstream ids(std::string(argv[3])+"/token-ids.i32",std::ios::binary);ids.write(reinterpret_cast<char*>(tokens.data()),4096);}
    Capture capture{argv[3],"prefix"};auto cp=llama_context_default_params();
    cp.n_ctx=1024;cp.n_batch=1024;cp.n_ubatch=1024;
    cp.flash_attn_type=LLAMA_FLASH_ATTN_TYPE_ENABLED;cp.type_k=GGML_TYPE_F16;cp.type_v=GGML_TYPE_F16;
    if(capture_mode){cp.cb_eval=callback;cp.cb_eval_user_data=&capture;}
    auto*ctx=llama_init_from_model(model,cp);if(!ctx)return 4;
    if(llama_decode(ctx,llama_batch_get_one(tokens.data(),1023)))return 5;llama_synchronize(ctx);
    if(capture_mode){capture.phase="decode";if(llama_decode(ctx,llama_batch_get_one(tokens.data()+1023,1)))return 6;llama_synchronize(ctx);}
    else {
        auto timer=tc_install();std::vector<int>counts;std::vector<double>sums;
        auto run=[&](){
            // Restore fixed-position prefix outside timing; no cache advances between samples.
            if(!llama_memory_seq_rm(llama_get_memory(ctx),0,1023,-1))exit(7);
            tc_begin(timer);auto start=std::chrono::steady_clock::now();
            if(llama_decode(ctx,llama_batch_get_one(tokens.data()+1023,1)))exit(6);
            llama_synchronize(ctx);auto stop=std::chrono::steady_clock::now();
            double times[2];int count=tc_end(timer,times);if(count<=0)exit(8);
            counts.push_back(count);sums.push_back(times[0]*1e6);
            return Span{times[1]*1e6,std::chrono::duration<double,std::micro>(stop-start).count()};
        };
        NSMutableDictionary*result=[measure(run)mutableCopy];NSMutableArray*c=[NSMutableArray new],*s=[NSMutableArray new];
        for(size_t i=counts.size()-25;i<counts.size();i++){[c addObject:@(counts[i])];[s addObject:@(sums[i])];}
        result[@"kind"]=@"real_model_whole";result[@"includes"]=@"embedding, sixteen layers, final norm, Q6_K head; no sampling";
        result[@"position"]=@1023;result[@"command_buffer_counts"]=c;result[@"device_sum_samples_us"]=s;
        result[@"clock"]=@"first-to-last positive-duration command-buffer device span; synchronized host separately";
        emit(result);tc_uninstall(timer);
    }
    llama_free(ctx);llama_model_free(model);llama_backend_free();return 0;
}}
