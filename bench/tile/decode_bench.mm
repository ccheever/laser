// @ref LLP 0010#576-build-plan — TC4/TC6 hand-written reference experiments.
#include "decode_common.h"
#include "decode_reference.h"
#include <unistd.h>
using namespace decode;

static void overhead(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l){
    auto p=pipeline(d,l,@"empty_kernel",1,1,true),chain=pipeline(d,l,@"serial_chain");auto out=buffer(d,4);
    for(int n:{1,2,4,8,16,32,64,128,256}){
        auto desc=[MTLIndirectCommandBufferDescriptor new];desc.commandTypes=MTLIndirectCommandTypeConcurrentDispatch;desc.inheritPipelineState=YES;desc.inheritBuffers=YES;
        auto icb=[d newIndirectCommandBufferWithDescriptor:desc maxCommandCount:n options:MTLResourceStorageModeShared];
        for(int i=0;i<n;i++){auto cmd=[icb indirectComputeCommandAtIndex:i];[cmd concurrentDispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(32,1,1)];}
        for(NSString*form in @[@"one_encoder",@"many_encoders",@"many_command_buffers",@"indirect_concurrent",@"persistent_chain"]){
            auto encode=[&](id<MTLCommandBuffer>cb){
                if([form isEqual:@"persistent_chain"]){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:chain];[ce setBuffer:out offset:0 atIndex:0];uint count=n;[ce setBytes:&count length:4 atIndex:1];[ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(32,1,1)];[ce endEncoding];return;}
                if([form isEqual:@"indirect_concurrent"]){auto ce=[cb computeCommandEncoderWithDispatchType:MTLDispatchTypeConcurrent];[ce setComputePipelineState:p];[ce executeCommandsInBuffer:icb withRange:NSMakeRange(0,n)];[ce endEncoding];return;}
                bool many=[form isEqual:@"many_encoders"];id<MTLComputeCommandEncoder>ce=nil;
                if(!many){ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];}
                for(int i=0;i<n;i++){
                    if(many){ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];}
                    [ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(32,1,1)];if(many)[ce endEncoding];
                }
                if(!many)[ce endEncoding];
            };
            NSDictionary*result;
            if([form isEqual:@"many_command_buffers"]){
                result=measure([&](){
                    double gpu=0;auto start=std::chrono::steady_clock::now();
                    for(int i=0;i<n;i++)gpu+=submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];[ce dispatchThreadgroups:MTLSizeMake(1,1,1) threadsPerThreadgroup:MTLSizeMake(32,1,1)];[ce endEncoding];}).gpu;
                    return Span{gpu,std::chrono::duration<double,std::micro>(std::chrono::steady_clock::now()-start).count()};
                },n);
            }else result=timing(q,encode,[form isEqual:@"persistent_chain"]?1:n);
            NSMutableDictionary*r=[result mutableCopy];r[@"kind"]=@"overhead";r[@"form"]=form;r[@"N"]=@(n);r[@"gpu_us_per_logical_operation"]=@([r[@"median_us"]doubleValue]/n);
            if([form isEqual:@"persistent_chain"]){uint v=1;for(int i=0;i<n;i++)v=v*1664525u+1013904223u;bool ok=*(uint*)out.contents==v;r[@"correct"]=@(ok);if(!ok)exit(5);}
            if([form isEqual:@"many_command_buffers"])r[@"clock"]=@"sum of N individual command-buffer device durations; host includes N encode+commit+wait";
            emit(r);
        }
    }
}
static void dispatch_mv(id<MTLComputeCommandEncoder>ce,id<MTLComputePipelineState>p,id<MTLBuffer>w,size_t wo,id<MTLBuffer>x,id<MTLBuffer>y,size_t yo,int n,int k,int tg,int rows=1){
    [ce setComputePipelineState:p];[ce setBuffer:w offset:wo atIndex:0];[ce setBuffer:x offset:0 atIndex:1];[ce setBuffer:y offset:yo atIndex:2];
    uint ds[4]={uint(k),uint(n),0,0};[ce setBytes:ds length:16 atIndex:3];
    [ce dispatchThreadgroups:MTLSizeMake((n+rows*(tg/32)-1)/(rows*(tg/32)),1,1) threadsPerThreadgroup:MTLSizeMake(tg,1,1)];
}
static void gemv(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,bool quick,bool final=false){
    for(auto dims:std::vector<std::pair<int,int>>{{2048,2048},{512,2048},{8192,2048},{2048,8192}})@autoreleasepool{
        int n=dims.first,k=dims.second;Random rng;Q4 weights(n,k,rng);Vec x(k);for(auto&v:x)v=rng.halfval();auto ref=weights.mv(x);
        auto w=buffer(d,weights.bytes.size(),weights.bytes.data()),xb=buffer(d,k*4,x.data()),y=buffer(d,n*4);
        for(bool split:{false,true})for(int rows:{1,2,4})for(int tg:{64,128,256})for(int u:{1,2,4}){
            if(quick&&(rows!=1||tg!=128||u!=1))continue;
            if(final&&(rows!=1||tg!=(n==8192?256:k==8192?64:128)||u!=(n==8192?2:1)))continue;auto p=pipeline(d,l,@"q4_mv",rows,u,false,split);
            auto enc=[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];dispatch_mv(ce,p,w,0,xb,y,0,n,k,tg,rows);[ce endEncoding];};
            memset(y.contents,0xff,n*4);submit(q,enc);auto val=check((float*)y.contents,ref,.002,.0002);require(val);
            NSMutableDictionary*r=[timing(q,enc)mutableCopy];r[@"kind"]=@"gemv";r[@"N"]=@(n);r[@"K"]=@(k);r[@"rows_per_simd"]=@(rows);r[@"threads"]=@(tg);r[@"unroll"]=@(u);
            require(check((float*)y.contents,ref,.002,.0002));
            r[@"bytes"]=@(weights.bytes.size()+k*4+n*4);r[@"GB_s"]=@([r[@"bytes"]doubleValue]/[r[@"median_us"]doubleValue]/1000);r[@"validation"]=val;r[@"static_threadgroup_bytes"]=@(p.staticThreadgroupMemoryLength);r[@"split_accumulators"]=@(split);emit(r);
        }
    }
}
static void validate_dequant(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l){
    constexpr int blocks=65536;Random rng;Q4 w(blocks,32,rng);int finite=0;
    for(int bits=0;bits<blocks;bits++){
        uint16_t scale=uint16_t(bits);if((bits&0x7c00)==0x7c00)scale=0;else finite++;
        memcpy(w.bytes.data()+bits*18,&scale,2);
        for(int j=0;j<16;j++)w.bytes[bits*18+2+j]=uint8_t(j|((15-j)<<4));
    }
    auto wb=buffer(d,w.bytes.size(),w.bytes.data()),out=buffer(d,size_t(blocks)*32*4);memset(out.contents,0xff,out.length);
    auto p=pipeline(d,l,@"dequant_probe");submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:p];bind(ce,@[wb,out]);[ce dispatchThreads:MTLSizeMake(blocks*4,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];[ce endEncoding];});
    int normal=0,subnormal=0,zero_sign=0,nonzero=0;double worst=0;
    for(int b=0;b<blocks;b++)for(int j=0;j<32;j++){
        float ref=w.weight(b,j),got=((float*)out.contents)[b*32+j];if(memcmp(&ref,&got,4)){
            if(ref==0&&got==0)zero_sign++;
            else{nonzero++;if((b&0x7c00)==0)subnormal++;else normal++;worst=std::max(worst,std::abs(double(ref)-got));}
        }
    }
    emit(@{@"kind":@"dequant_exhaustive",@"finite_scale_encodings":@(finite),@"checked_outputs":@(blocks*32),@"distinct_q_per_scale":@16,
           @"normal_scale_mismatches":@(normal),@"subnormal_scale_mismatches":@(subnormal),@"zero_sign_mismatches":@(zero_sign),@"nonzero_mismatches":@(nonzero),@"max_abs_error":@(worst),
           @"reference":@"every finite fp16 encoding, every signed nibble; CPU exact fp32 multiply; nonfinite scale encodings replaced by +0"});
    if(nonzero||zero_sign)exit(5);
}
static void validate_gemv(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l){
    for(auto dims:std::vector<std::pair<int,int>>{{2048,2048},{512,2048},{8192,2048},{2048,8192}}){
        int n=dims.first,k=dims.second;Random rng;Q4 w(n,k,rng);auto wb=buffer(d,w.bytes.size(),w.bytes.data()),xb=buffer(d,k*4),out=buffer(d,n*4);
        for(std::string corpus:{"full_fp32","alternating","zero"}){
            Vec x(k);for(int i=0;i<k;i++)x[i]=corpus=="zero"?0:corpus=="alternating"?float((i%2?1:-1)*(1+float(i%7)*.001f)):(int(rng.next()&0xffffff)-0x800000)/8388608.f;
            memcpy(xb.contents,x.data(),k*4);auto ref=w.mv(x);
            for(bool split:{false,true})for(int r:{1,2,4}){
                auto p=pipeline(d,l,@"q4_mv",r,2,false,split);memset(out.contents,0xff,n*4);submit(q,[&](id<MTLCommandBuffer>cb){auto ce=[cb computeCommandEncoder];dispatch_mv(ce,p,wb,0,xb,out,0,n,k,128,r);[ce endEncoding];});
                auto val=check((float*)out.contents,ref,.002,.0002);require(val);emit(@{@"kind":@"gemv_corpus",@"N":@(n),@"K":@(k),@"corpus":@(corpus.c_str()),@"rows_per_simd":@(r),@"split_accumulators":@(split),@"validation":val});
            }
        }
    }
}
static void validate_attention(id<MTLDevice>d,id<MTLCommandQueue>queue,id<MTLLibrary>lib){
    auto split_pipeline=pipeline(d,lib,@"attn_split"),combine_pipeline=pipeline(d,lib,@"attn_combine");
    Random rng;
    for(std::string corpus:{"uniform","peaked","signed"}){
        Vec q(H);std::vector<__fp16>keys(KH*L*D),vals(keys.size());
        for(auto&v:q)v=corpus=="uniform"?0:corpus=="peaked"?1:rng.halfval(8);
        for(int h=0;h<KH;h++)for(int t=0;t<L;t++)for(int j=0;j<D;j++){
            int i=(h*L+t)*D+j;
            keys[i]=(__fp16)(corpus=="peaked"?(t==317?50.f:0.f):rng.halfval(4));
            vals[i]=(__fp16)rng.halfval();
        }
        auto ref=attention_reference(q,keys,vals);
        auto qb=buffer(d,H*4,q.data()),kb=buffer(d,keys.size()*2,keys.data()),vb=buffer(d,vals.size()*2,vals.data());
        auto parts=buffer(d,QH*64*66*4),out=buffer(d,H*4);
        for(uint splits:{4,8,16,32,64})for(int threads:{32,64,128,256}){
            memset(parts.contents,0xff,parts.length);memset(out.contents,0xff,out.length);
            submit(queue,[&](id<MTLCommandBuffer>cb){
                auto ce=[cb computeCommandEncoder];[ce setComputePipelineState:split_pipeline];bind(ce,@[qb,kb,vb,parts]);
                [ce setBytes:&splits length:4 atIndex:4];
                [ce dispatchThreadgroups:MTLSizeMake(QH,splits,1) threadsPerThreadgroup:MTLSizeMake(threads,1,1)];
                [ce memoryBarrierWithScope:MTLBarrierScopeBuffers];
                [ce setComputePipelineState:combine_pipeline];bind(ce,@[parts,out]);[ce setBytes:&splits length:4 atIndex:2];
                [ce dispatchThreads:MTLSizeMake(H,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];[ce endEncoding];
            });
            NSMutableDictionary*val=[check((float*)out.contents,ref)mutableCopy];
            val[@"reference"]=@"all outputs; ascending fp32 dot, stable full-L softmax, ascending fp32 weighted sum";
            require(val);emit(@{@"kind":@"attention_corpus",@"corpus":@(corpus.c_str()),@"splits":@(splits),@"threads":@(threads),@"validation":val});
        }
    }
}
struct Layer {
    id<MTLDevice>d;id<MTLCommandQueue>q;id<MTLLibrary>lib;Fixture&f;
    std::map<std::string,id<MTLComputePipelineState>>ps;
    id<MTLBuffer>x,g1,g2,wqkv,wo,wgu,wd,kc,vc,trig,n1,n2,qkv,parts,att,o,res,gate,up,ff,down,out;
    int tg=128,splits=16,atg=128,qg=128,fg=128;
    Layer(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,Fixture&f,bool split=false):d(d),q(q),lib(l),f(f){
        for(NSString*name in @[@"rmsnorm",@"q4_mv",@"rope_only",@"append_kv",@"rope_append",@"qkv_fused",@"attn_split",@"attn_combine",@"residual",@"silu_mul",@"mv_residual",@"gate_up",@"gate_up_norm"])ps[name.UTF8String]=pipeline(d,l,name,1,1,false,split);
        x=buffer(d,H*4,f.x.data());g1=buffer(d,H*4,f.g1.data());g2=buffer(d,H*4,f.g2.data());
        wqkv=buffer(d,f.qkv.bytes.size(),f.qkv.bytes.data());wo=buffer(d,f.o.bytes.size(),f.o.bytes.data());wgu=buffer(d,f.gu.bytes.size(),f.gu.bytes.data());wd=buffer(d,f.down.bytes.size(),f.down.bytes.data());
        kc=buffer(d,f.kc.size()*2,f.kc.data());vc=buffer(d,f.vc.size()*2,f.vc.data());
        float tr[64];for(int j=0;j<32;j++){float theta=POS*std::pow(10000.f,-float(2*j)/64);tr[j]=std::cos(theta);tr[32+j]=std::sin(theta);}trig=buffer(d,sizeof(tr),tr);
        n1=buffer(d,H*4);n2=buffer(d,H*4);qkv=buffer(d,(H+1024)*4);parts=buffer(d,32*64*66*4);att=buffer(d,H*4);
        o=buffer(d,H*4);res=buffer(d,H*4);gate=buffer(d,F*4);up=buffer(d,F*4);ff=buffer(d,F*4);down=buffer(d,H*4);out=buffer(d,H*4);
    }
    void poison(){for(id<MTLBuffer>b in @[n1,n2,qkv,parts,att,o,res,gate,up,ff,down,out])memset(b.contents,0xff,b.length);}
    void grid(id<MTLComputeCommandEncoder>ce,std::string name,NSArray<id<MTLBuffer>>*bs,int count,int threads=128){
        [ce setComputePipelineState:ps.at(name)];bind(ce,bs);[ce dispatchThreads:MTLSizeMake(count,1,1) threadsPerThreadgroup:MTLSizeMake(threads,1,1)];
    }
    void groups(id<MTLComputeCommandEncoder>ce,std::string name,NSArray<id<MTLBuffer>>*bs,int count,int threads){
        [ce setComputePipelineState:ps.at(name)];bind(ce,bs);[ce dispatchThreadgroups:MTLSizeMake(count,1,1) threadsPerThreadgroup:MTLSizeMake(threads,1,1)];
    }
    void mv(id<MTLComputeCommandEncoder>ce,id<MTLBuffer>w,size_t off,id<MTLBuffer>in,id<MTLBuffer>dest,size_t doff,int n,int k){dispatch_mv(ce,ps.at("q4_mv"),w,off,in,dest,doff,n,k,tg);}
    void barrier(id<MTLComputeCommandEncoder>ce){[ce memoryBarrierWithScope:MTLBarrierScopeBuffers];}
    void norm(id<MTLComputeCommandEncoder>ce,id<MTLBuffer>in,id<MTLBuffer>gain,id<MTLBuffer>dest){groups(ce,"rmsnorm",@[in,gain,dest],1,256);barrier(ce);}
    void projection_residual(id<MTLComputeCommandEncoder>ce,id<MTLBuffer>w,id<MTLBuffer>in,id<MTLBuffer>skip,id<MTLBuffer>dest,int k){
        [ce setComputePipelineState:ps.at("mv_residual")];bind(ce,@[w,in,skip,dest]);uint kk=k;[ce setBytes:&kk length:4 atIndex:4];
        [ce dispatchThreadgroups:MTLSizeMake(H/(tg/32),1,1) threadsPerThreadgroup:MTLSizeMake(tg,1,1)];barrier(ce);
    }
    void attention(id<MTLComputeCommandEncoder>ce){
        [ce setComputePipelineState:ps.at("attn_split")];bind(ce,@[qkv,kc,vc,parts]);uint ss=splits;[ce setBytes:&ss length:4 atIndex:4];
        [ce dispatchThreadgroups:MTLSizeMake(32,splits,1) threadsPerThreadgroup:MTLSizeMake(atg,1,1)];barrier(ce);
        [ce setComputePipelineState:ps.at("attn_combine")];bind(ce,@[parts,att]);[ce setBytes:&ss length:4 atIndex:2];
        [ce dispatchThreads:MTLSizeMake(H,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];barrier(ce);
    }
    void encode(id<MTLCommandBuffer>cb,const std::string&form){
        auto ce=[cb computeCommandEncoder];
        if(form=="unfused"||form=="hoisted"||form=="gate_fold"){
            norm(ce,x,g1,n1);
            if(form=="unfused"){
                mv(ce,wqkv,0,n1,qkv,0,H,H);mv(ce,wqkv,size_t(H)*(H/32)*18,n1,qkv,H*4,512,H);mv(ce,wqkv,size_t(H+512)*(H/32)*18,n1,qkv,(H+512)*4,512,H);barrier(ce);
                [ce setComputePipelineState:ps.at("rope_only")];[ce setBuffer:qkv offset:0 atIndex:0];[ce setBuffer:qkv offset:H*4 atIndex:1];[ce setBuffer:trig offset:0 atIndex:2];
                [ce dispatchThreads:MTLSizeMake(1280,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];barrier(ce);
                [ce setComputePipelineState:ps.at("append_kv")];[ce setBuffer:qkv offset:H*4 atIndex:0];[ce setBuffer:qkv offset:(H+512)*4 atIndex:1];[ce setBuffer:kc offset:0 atIndex:2];[ce setBuffer:vc offset:0 atIndex:3];
                [ce dispatchThreads:MTLSizeMake(512,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];barrier(ce);
            }else{
                mv(ce,wqkv,0,n1,qkv,0,H+1024,H);barrier(ce);
                [ce setComputePipelineState:ps.at("rope_append")];[ce setBuffer:qkv offset:0 atIndex:0];[ce setBuffer:qkv offset:H*4 atIndex:1];[ce setBuffer:qkv offset:(H+512)*4 atIndex:2];[ce setBuffer:kc offset:0 atIndex:3];[ce setBuffer:vc offset:0 atIndex:4];[ce setBuffer:trig offset:0 atIndex:5];
                [ce dispatchThreads:MTLSizeMake(1024,1,1) threadsPerThreadgroup:MTLSizeMake(128,1,1)];barrier(ce);
            }
        }else{groups(ce,"qkv_fused",@[wqkv,x,g1,qkv,kc,vc,trig],1536/(qg/32),qg);barrier(ce);}
        attention(ce);
        if(form=="unfused"){
            mv(ce,wo,0,att,o,0,H,H);barrier(ce);grid(ce,"residual",@[o,x,res],H);barrier(ce);
            norm(ce,res,g2,n2);mv(ce,wgu,0,n2,gate,0,F,H);mv(ce,wgu,size_t(F)*(H/32)*18,n2,up,0,F,H);barrier(ce);
            grid(ce,"silu_mul",@[gate,up,ff],F);barrier(ce);mv(ce,wd,0,ff,down,0,H,F);barrier(ce);grid(ce,"residual",@[down,res,out],H);
        }else{
            projection_residual(ce,wo,att,x,res,H);
            if(form=="hoisted"||form=="qkv_fold"){norm(ce,res,g2,n2);groups(ce,"gate_up",@[wgu,n2,ff],F/(tg/32),tg);}
            else groups(ce,"gate_up_norm",@[wgu,res,g2,ff],F/(fg/32),fg);
            barrier(ce);projection_residual(ce,wd,ff,res,out,F);
        }
        [ce endEncoding];
    }
    void stage(id<MTLCommandBuffer>cb,const std::string&name){
        auto ce=[cb computeCommandEncoder];
        if(name=="norm1")norm(ce,x,g1,n1);
        else if(name=="qkv_joined")mv(ce,wqkv,0,n1,qkv,0,H+1024,H);
        else if(name=="qkv_fold")groups(ce,"qkv_fused",@[wqkv,x,g1,qkv,kc,vc,trig],1536/(qg/32),qg);
        else if(name=="attention")attention(ce);
        else if(name=="o_residual")projection_residual(ce,wo,att,x,res,H);
        else if(name=="norm2")norm(ce,res,g2,n2);
        else if(name=="gate_up")groups(ce,"gate_up",@[wgu,n2,ff],F/(tg/32),tg);
        else if(name=="gate_fold")groups(ce,"gate_up_norm",@[wgu,res,g2,ff],F/(fg/32),fg);
        else if(name=="down_residual")projection_residual(ce,wd,ff,res,out,F);
        else exit(9);
        [ce endEncoding];
    }
    NSDictionary*validate(const std::string&form){
        NSMutableDictionary*all=[NSMutableDictionary new];
        for(auto kv:std::vector<std::pair<std::string,id<MTLBuffer>>>{{"q",qkv},{"attn",att},{"resid",res},{"ff",ff},{"out",out}}){auto v=check((float*)kv.second.contents,f.gold.at(kv.first));require(v);all[@(kv.first.c_str())]=v;}
        if(form=="unfused"||form=="hoisted"){for(auto kv:std::vector<std::pair<std::string,id<MTLBuffer>>>{{"norm1",n1},{"norm2",n2}}){auto v=check((float*)kv.second.contents,f.gold.at(kv.first));require(v);all[@(kv.first.c_str())]=v;}}
        int changed=0,fails=0;double err=0;auto kk=(__fp16*)kc.contents,vv=(__fp16*)vc.contents;
        for(int h=0;h<8;h++)for(int t=0;t<L;t++)for(int j=0;j<64;j++){
            int i=(h*L+t)*64+j;
            if(t!=POS){if(memcmp(kk+i,f.kc.data()+i,2)||memcmp(vv+i,f.vc.data()+i,2))changed++;}
            else{float kr=float((__fp16)f.gold.at("k")[h*64+j]),vr=float((__fp16)f.gold.at("v")[h*64+j]);double e=std::max(std::abs(float(kk[i])-kr),std::abs(float(vv[i])-vr));err=std::max(err,e);if(!std::isfinite(float(kk[i]))||!std::isfinite(float(vv[i]))||e>.002+.0005*std::max(std::abs(kr),std::abs(vr)))fails++;}
        }
        all[@"cache"]=@{@"checked_elements":@(2*8*L*64),@"unchanged_prefix_failures":@(changed),@"append_failures":@(fails),@"max_append_abs_error":@(err)};
        if(changed||fails){emit(@{@"kind":@"cache_validation_failure",@"validation":all});exit(5);}return all;
    }
};
static void layer(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,Fixture&f,bool quick,bool final=false,bool wide=false,
                  int final_qg=512,int final_fg=512,int final_splits=8,int final_atg=256,const std::string&only=""){
    for(bool split:{false,true}){
    if(!only.empty()&&split)continue;
    Layer a(d,q,l,f,split);
    auto split_choices=final?std::vector<int>{final_splits}:std::vector<int>{8,16,32};
    auto attention_choices=final?std::vector<int>{final_atg}:std::vector<int>{32,128};
    for(int tg:{64,128,256,512,1024})for(int ss:split_choices)for(int atg:attention_choices){
        if(!wide&&tg>256)continue;
        if(wide&&(tg<256||ss!=16||atg!=128))continue;
        if(quick&&(tg!=128||ss!=16||atg!=128))continue;
        if(final&&tg!=256)continue;
        a.tg=wide?256:tg;a.qg=final?final_qg:tg;a.fg=final?final_fg:tg;a.splits=ss;a.atg=atg;
        for(std::string form:{"unfused","fused","hoisted","qkv_fold","gate_fold"}){
            if(!only.empty()&&only!=form)continue;
            a.poison();memcpy(a.kc.contents,f.kc.data(),f.kc.size()*2);memcpy(a.vc.contents,f.vc.data(),f.vc.size()*2);
            auto enc=[&](id<MTLCommandBuffer>cb){a.encode(cb,form);};submit(q,enc);auto val=a.validate(form);
            int count=form=="unfused"?16:form=="fused"?6:form=="hoisted"?9:form=="qkv_fold"?7:8;
            NSMutableDictionary*r=[timing(q,enc,count)mutableCopy];r[@"kind"]=@"layer";r[@"form"]=@(form.c_str());r[@"threads"]=@(tg);r[@"splits"]=@(ss);r[@"attention_threads"]=@(atg);r[@"validation"]=val;r[@"split_accumulators"]=@(split);
            r[@"projection_threads"]=@(a.tg);r[@"qkv_threads"]=@(a.qg);r[@"gate_threads"]=@(a.fg);
            a.validate(form);
            r[@"activation_dtype"]=@"fp32; fp16 resident KV cache";r[@"context_length"]=@(L);emit(r);
        }
    }
    }
}
static void tune(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,Fixture&f){
    Layer a(d,q,l,f);a.tg=256;
    for(int qg:{256,512,1024})for(int fg:{256,512,1024})for(int ss:{4,8,16,32,64})for(int atg:{64,128,256}){
        a.qg=qg;a.fg=fg;a.splits=ss;a.atg=atg;a.poison();
        memcpy(a.kc.contents,f.kc.data(),f.kc.size()*2);memcpy(a.vc.contents,f.vc.data(),f.vc.size()*2);
        auto enc=[&](id<MTLCommandBuffer>cb){a.encode(cb,"fused");};submit(q,enc);auto val=a.validate("fused");
        NSMutableDictionary*result=[timing(q,enc,6)mutableCopy];a.validate("fused");result[@"kind"]=@"layer_tune";
        result[@"qkv_threads"]=@(qg);result[@"gate_threads"]=@(fg);result[@"splits"]=@(ss);result[@"attention_threads"]=@(atg);result[@"projection_threads"]=@256;result[@"validation"]=val;emit(result);
    }
}
static void profile(id<MTLDevice>d,id<MTLCommandQueue>q,id<MTLLibrary>l,Fixture&f){
    Layer a(d,q,l,f);a.tg=256;a.atg=256;a.splits=8;
    for(int folded:{256,512,1024}){
        a.qg=folded;a.fg=folded;
        for(std::string name:{"norm1","qkv_joined","qkv_fold","attention","o_residual","norm2","gate_up","gate_fold","down_residual"}){
            // Valid resident intermediates before each isolated stage. These spans
            // include separate command-buffer floors and cannot be added as a layer.
            submit(q,[&](id<MTLCommandBuffer>cb){a.encode(cb,"unfused");});a.validate("unfused");
            auto encode=[&](id<MTLCommandBuffer>cb){a.stage(cb,name);};
            NSMutableDictionary*result=[timing(q,encode,name=="attention"?2:1)mutableCopy];
            std::string key=name=="norm1"||name=="norm2"?name:name=="qkv_joined"?"q_raw":name=="qkv_fold"?"q":name=="attention"?"attn":name=="o_residual"?"resid":name=="down_residual"?"out":"ff";
            id<MTLBuffer>dest=name=="norm1"?a.n1:name=="norm2"?a.n2:name=="qkv_joined"||name=="qkv_fold"?a.qkv:name=="attention"?a.att:name=="o_residual"?a.res:name=="down_residual"?a.out:a.ff;
            auto val=check((float*)dest.contents,f.gold.at(key));require(val);
            result[@"kind"]=@"layer_stage";result[@"stage"]=@(name.c_str());result[@"folded_norm_threads"]=@(folded);result[@"projection_threads"]=@256;result[@"validation"]=val;emit(result);
        }
    }
}
int main(int argc,const char**argv){@autoreleasepool{
    std::string mode=argc>1?argv[1]:"quick";bool quick=mode=="quick";
    if(mode=="fixture"){Fixture f;f.reference();save_fixture(f,"bench/tile/.build/decode-fixture");emit(@{@"kind":@"fixture",@"path":@"bench/tile/.build/decode-fixture",@"seed":@"0xcafef00d",@"reference":@"serial fp32 std::fma; all intermediates and outputs",@"atol":@.002,@"rtol":@.0005});return 0;}
    auto d=MTLCreateSystemDefaultDevice();if(!d){fprintf(stderr,"No Metal device\n");return 1;}auto q=[d newCommandQueue];
    emit(@{@"kind":@"environment",@"name":d.name,@"load":load(),@"utc":stamp(),@"pid":@(getpid()),@"unofficial":@YES});
    NSError*e=nil;auto src=[NSString stringWithContentsOfFile:@"bench/tile/decode_kernels.metal" encoding:NSUTF8StringEncoding error:&e];if(!src){fprintf(stderr,"source: %s\n",e.description.UTF8String);return 2;}auto lib=library(d,src);
    if(mode=="overhead")overhead(d,q,lib);
    if(mode=="validate"){validate_dequant(d,q,lib);validate_gemv(d,q,lib);validate_attention(d,q,lib);}
    if(mode=="gemv"||mode=="gemv-final"||quick)gemv(d,q,lib,quick,mode=="gemv-final");
    if(mode=="layer"||mode=="layer-final"||mode=="layer-wide"||quick){
        int qg=argc>2?atoi(argv[2]):512,fg=argc>3?atoi(argv[3]):512,ss=argc>4?atoi(argv[4]):8,atg=argc>5?atoi(argv[5]):256;
        auto folded_ok=[](int n){return n==256||n==512||n==1024;};
        if(!folded_ok(qg)||!folded_ok(fg)||ss<4||ss>64||L%ss||atg<32||atg>256||atg%32){fprintf(stderr,"invalid layer schedule\n");return 2;}
        Fixture f;f.reference();layer(d,q,lib,f,quick,mode=="layer-final",mode=="layer-wide",qg,fg,ss,atg);
    }
    if(mode=="layer-profile"){Fixture f;f.reference();profile(d,q,lib,f);}
    if(mode=="layer-tune"){Fixture f;f.reference();tune(d,q,lib,f);}
    if(mode=="layer-one"){
        std::string form=argc>2?argv[2]:"fused";
        if(form!="fused"&&form!="unfused"&&form!="hoisted"&&form!="qkv_fold"&&form!="gate_fold")return 2;
        Fixture f;f.reference();layer(d,q,lib,f,false,true,false,512,512,8,256,form);
    }
}}
