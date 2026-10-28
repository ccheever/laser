// Equivalent MUL_MAT harness: same pinned GGML backend, exact requested shapes,
// device timestamps, resident tensors, and an ascending-K CPU fp32 reference.
#import <Foundation/Foundation.h>
#include <ggml.h>
#include <ggml-alloc.h>
#include <ggml-backend.h>
#include <ggml-metal.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <vector>

extern "C" void* tc_install();
extern "C" const char* tc_class(void*);
extern "C" void tc_uninstall(void*);
extern "C" void tc_begin(void*);
extern "C" int tc_end(void*,double*);
static NSArray*load(){double a[3];getloadavg(a,3);return @[@(a[0]),@(a[1]),@(a[2])];}
static void emit(NSDictionary*r){auto data=[NSJSONSerialization dataWithJSONObject:r options:NSJSONWritingSortedKeys error:nil];puts([[NSString alloc]initWithData:data encoding:NSUTF8StringEncoding].UTF8String);fflush(stdout);}
int main(int argc,const char**argv){@autoreleasepool{
    bool converted=argc>1 && strcmp(argv[1],"f16-converted")==0;
    void*timer=tc_install();
    emit(@{@"kind":@"llama_environment",@"tag":@"b7999",@"sha":@"0c1f39a9ae68d502bc73b2901e6985ae9f4557a1",@"hook_class":@(tc_class(timer)),@"load":load()});
    auto backend=ggml_backend_metal_init();if(!backend)return 2;
    for(auto dims:std::vector<std::pair<int,int>>{{2048,2048},{512,2048},{8192,2048},{2048,8192}}){
        int N=dims.first,K=dims.second;
        ggml_init_params params={ggml_tensor_overhead()*16+ggml_graph_overhead_custom(32,false),nullptr,true};
        auto ctx=ggml_init(params);auto w=ggml_new_tensor_2d(ctx,GGML_TYPE_Q4_0,K,N);
        auto x=ggml_new_tensor_2d(ctx,converted?GGML_TYPE_F16:GGML_TYPE_F32,K,1);
        auto input=converted?ggml_cast(ctx,x,GGML_TYPE_F32):x;
        auto out=ggml_mul_mat(ctx,w,input);ggml_set_output(out);
        auto graph=ggml_new_graph_custom(ctx,32,false);ggml_build_forward_expand(graph,out);
        auto buffer=ggml_backend_alloc_ctx_tensors(ctx,backend);if(!buffer)return 3;
        uint32_t rng=0xcafef00d;auto random=[&](){rng^=rng<<13;rng^=rng>>17;rng^=rng<<5;return rng;};
        std::vector<uint8_t> weights(N*(K/32)*18);std::vector<float>xf(K);std::vector<__fp16>xh(K);
        for(size_t block=0;block<weights.size()/18;block++){
            __fp16 scale=(__fp16)((random()%10001+1)/65536.f);
            memcpy(weights.data()+block*18,&scale,2);
            for(int i=0;i<16;i++)weights[block*18+2+i]=uint8_t(random());
        }
        for(int i=0;i<K;i++){xh[i]=(__fp16)((int(random()%20001)-10000)/16384.f);xf[i]=float(xh[i]);}
        ggml_backend_tensor_set(w,weights.data(),0,weights.size());
        ggml_backend_tensor_set(x,converted?(void*)xh.data():(void*)xf.data(),0,K*(converted?2:4));
        auto run=[&](){auto status=ggml_backend_graph_compute(backend,graph);ggml_backend_synchronize(backend);if(status!=GGML_STATUS_SUCCESS)exit(3);};
        auto warm_start=std::chrono::steady_clock::now();int warm_runs=0;
        do{run();warm_runs++;}while(warm_runs<5||std::chrono::duration<double>(std::chrono::steady_clock::now()-warm_start).count()<0.25);
        NSArray*before=load();NSMutableArray*gpu=[NSMutableArray new],*host=[NSMutableArray new],*counts=[NSMutableArray new];std::vector<double>g,h;
        for(int i=0;i<25;i++){
            tc_begin(timer);auto start=std::chrono::steady_clock::now();run();auto end=std::chrono::steady_clock::now();
            double vals[2];int count=tc_end(timer,vals);if(count<=0){fprintf(stderr,"timestamp count=%d\n",count);ggml_backend_buffer_free(buffer);ggml_free(ctx);ggml_backend_free(backend);return 4;}
            double us=vals[1]*1e6,wall=std::chrono::duration<double,std::micro>(end-start).count();
            g.push_back(us);h.push_back(wall);[gpu addObject:@(us)];[host addObject:@(wall)];[counts addObject:@(count)];
        }
        NSArray*after=load();std::sort(g.begin(),g.end());std::sort(h.begin(),h.end());
        std::vector<float>actual(N);ggml_backend_tensor_get(out,actual.data(),0,N*4);
        double maxerr=0,rms=0;int failures=0;
        for(int n=0;n<N;n++){
            float ref=0;
            for(int k=0;k<K;k++){
                size_t off=(size_t(n)*(K/32)+k/32)*18;__fp16 scale;memcpy(&scale,weights.data()+off,2);
                uint8_t qs=weights[off+2+(k%16)];int q=(k%32<16?qs&15:qs>>4)-8;
                float weight=float(scale)*q;
                ref=std::fma(weight,xf[k],ref);
            }
            double err=fabs(actual[n]-ref);maxerr=std::max(maxerr,err);rms+=err*err;
            if(!std::isfinite(actual[n])||err>0.002+0.0002*fabs(ref))failures++;
        }
        emit(@{@"kind":@"llama",@"arm":converted?@"Q4_0 x f16 via GPU cast to f32":@"Q4_0 x f32",@"M":@1,@"N":@(N),@"K":@(K),@"median_us":@(g[12]),@"host_median_us":@(h[12]),@"samples_us":gpu,@"host_samples_us":host,@"command_buffer_counts":counts,@"warmup":@(warm_runs),@"warmup_min_seconds":@0.25,@"runs":@25,@"load_before":before,@"load_after":after,@"unofficial":@YES,@"bytes":@(weights.size()+K*(converted?2:4)+N*4+(converted?K*8:0)),@"FLOPs":@(2ll*N*K),@"clock":@"Metal command buffer GPUStartTime/GPUEndTime span",@"utc":[[NSISO8601DateFormatter new]stringFromDate:[NSDate date]],@"validation":@{@"reference":@"CPU all N outputs, ascending K fp32 fma, exact fp32 Q4_0 dequant",@"max_abs_error":@(maxerr),@"rms_error":@(sqrt(rms/N)),@"failures":@(failures),@"checked_elements":@(N),@"envelope":@"abs(error) <= 0.002 + 0.0002*abs(reference)"}});
        ggml_backend_buffer_free(buffer);ggml_free(ctx);if(failures)return 5;
    }
    ggml_backend_free(backend);tc_uninstall(timer);
}}
