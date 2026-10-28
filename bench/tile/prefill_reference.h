// @ref LLP 0010#53-what-the-meaning-covers-and-floats — ordered reference, local replay.
#pragma once
#include "decode_reference.h"
#include <arm_neon.h>
#include <atomic>
#include <thread>
#include <limits>
namespace prefill {
using decode::Vec;using decode::Q4;
constexpr int M=512,H=2048,F=8192,D=64;
constexpr double U=1./16777216.;
inline double gamma(int n){double u=n*U;return u/(1-u);}
template<class Fn>static void parallel(int n,Fn fn){
    std::atomic<int>next{0};std::vector<std::thread>threads;
    for(int i=0;i<8;i++)threads.emplace_back([&]{for(int j;(j=next.fetch_add(1))<n;)fn(j);});
    for(auto&t:threads)t.join();
}
template<class T>static std::vector<T>read(const std::string&path){std::ifstream f(path,std::ios::binary|std::ios::ate);if(!f){fprintf(stderr,"missing %s\n",path.c_str());exit(7);}auto bytes=f.tellg();if(bytes<0||size_t(bytes)%sizeof(T))exit(7);std::vector<T>out(size_t(bytes)/sizeof(T));f.seekg(0);f.read((char*)out.data(),bytes);return out;}
static Vec norm(const Vec&x,const Vec&g){Vec out(x.size());parallel(M,[&](int t){float s=0;for(int j=0;j<H;j++)s=std::fma(x[t*H+j],x[t*H+j],s);float inv=1/std::sqrt(s/H+1e-5f);for(int j=0;j<H;j++)out[t*H+j]=(x[t*H+j]*inv)*g[j];});return out;}
// Vector lanes are different output tokens; every coordinate still executes
// exactly K ascending fp32 FMA operations. No reduction across SIMD lanes.
static Vec mm(const Q4&w,const Vec&x){
    if(x.size()!=size_t(M*w.k))exit(7);Vec xt(x.size()),yt(size_t(w.n)*M),y(size_t(M)*w.n);
    for(int t=0;t<M;t++)for(int k=0;k<w.k;k++)xt[size_t(k)*M+t]=x[size_t(t)*w.k+k];
    parallel(w.n,[&](int row){float*o=yt.data()+size_t(row)*M;for(int k=0;k<w.k;k++){float wt=w.weight(row,k);const float*a=xt.data()+size_t(k)*M;for(int t=0;t<M;t+=4)vst1q_f32(o+t,vfmaq_n_f32(vld1q_f32(o+t),vld1q_f32(a+t),wt));}});
    for(int t=0;t<M;t++)for(int r=0;r<w.n;r++)y[size_t(t)*w.n+r]=yt[size_t(r)*M+t];return y;
}
struct Rotated {Vec q;std::vector<__fp16>k,v;};
static Rotated rotary(const Vec&raw,const Vec&trig){Rotated r{Vec(M*H),std::vector<__fp16>(8*M*64),std::vector<__fp16>(8*M*64)};
    for(int t=0;t<M;t++){for(int h=0;h<40;h++)for(int j=0;j<32;j++){float a=raw[t*3072+h*64+j],b=raw[t*3072+h*64+j+32],c=trig[t*64+j],s=trig[t*64+j+32];float x=a*c-b*s,y=a*s+b*c;if(h<32){r.q[t*H+h*64+j]=x;r.q[t*H+h*64+j+32]=y;}else{int i=((h-32)*M+t)*64+j;r.k[i]=(__fp16)x;r.k[i+32]=(__fp16)y;}}
        for(int h=0;h<8;h++)for(int d=0;d<64;d++)r.v[(h*M+t)*64+d]=(__fp16)raw[t*3072+H+512+h*64+d];}return r;}
static Vec attention(const Vec&q,const std::vector<__fp16>&k,const std::vector<__fp16>&v){Vec out(M*H);
    parallel(M*32,[&](int th){int t=th/32,h=th%32;Vec scores(t+1);float maxv=-INFINITY;for(int j=0;j<=t;j++){float s=0;for(int d=0;d<64;d++)s=std::fma(q[t*H+h*64+d],float(k[((h/4)*M+j)*64+d]),s);scores[j]=s*.125f;maxv=std::max(maxv,scores[j]);}float den=0;for(float&s:scores){s=std::exp(s-maxv);den+=s;}for(int d=0;d<64;d++){float y=0;for(int j=0;j<=t;j++)y=std::fma(scores[j]/den,float(v[((h/4)*M+j)*64+d]),y);out[t*H+h*64+d]=y;}});return out;
}
static Vec residual(Vec a,const Vec&b){for(size_t i=0;i<a.size();i++)a[i]+=b[i];return a;}
static Vec silu(const Vec&gu){Vec ff(M*F);for(int t=0;t<M;t++)for(int j=0;j<F;j++){float a=gu[t*2*F+j];ff[t*F+j]=(a/(1+std::exp(-a)))*gu[t*2*F+F+j];}return ff;}
struct Fixture {
    decode::Fixture base;Vec x,trig;std::map<std::string,Vec>gold;Rotated cache;
    Fixture():x(M*H),trig(M*64){std::copy(base.x.begin(),base.x.end(),x.begin());for(int t=1;t<M;t++)for(int j=0;j<H;j++)x[t*H+j]=base.rng.halfval();for(int t=0;t<M;t++)for(int j=0;j<32;j++){float theta=t*std::pow(10000.f,-float(2*j)/64);trig[t*64+j]=std::cos(theta);trig[t*64+j+32]=std::sin(theta);}}
    void reference(){gold["norm1"]=norm(x,base.g1);gold["qkv_raw"]=mm(base.qkv,gold["norm1"]);cache=rotary(gold["qkv_raw"],trig);gold["q"]=cache.q;gold["attn"]=attention(cache.q,cache.k,cache.v);gold["o_raw"]=mm(base.o,gold["attn"]);gold["resid"]=residual(gold["o_raw"],x);gold["norm2"]=norm(gold["resid"],base.g2);gold["gu_raw"]=mm(base.gu,gold["norm2"]);gold["ff"]=silu(gold["gu_raw"]);gold["down_raw"]=mm(base.down,gold["ff"]);gold["out"]=residual(gold["down_raw"],gold["resid"]);}
    void save(const std::string&dir){decode::save_fixture(base,dir);decode::write(dir+"/x.f32",x);decode::write(dir+"/trig.f32",trig);std::vector<__fp16>empty(8*M*64,(__fp16)NAN);decode::write(dir+"/kc.f16",empty);decode::write(dir+"/vc.f16",empty);for(auto&g:gold)decode::write(dir+"/gold-"+g.first+".f32",g.second);decode::write(dir+"/gold-kc.f16",cache.k);decode::write(dir+"/gold-vc.f16",cache.v);}
};
struct Stats {size_t count=0;double error=0,budget=0,fraction=0;};
static Stats compare(const char*name,const Vec&r,const Vec&a,const std::vector<double>&b){
    if(a.size()!=r.size()||b.size()!=r.size()){fprintf(stderr,"length mismatch %s\n",name);exit(5);}Stats s;
    for(size_t i=0;i<r.size();i++){double e=std::abs(double(a[i])-r[i]);if(!std::isfinite(a[i])||!std::isfinite(r[i])||!std::isfinite(b[i])||b[i]<0||e>b[i]){fprintf(stderr,"LOCAL REJECT %s[%zu] ref %.9g actual %.9g error %.9g bound %.9g\n",name,i,r[i],a[i],e,b[i]);exit(5);}s.count++;s.error=std::max(s.error,e);s.budget=std::max(s.budget,b[i]);s.fraction=std::max(s.fraction,b[i]?e/b[i]:0);}
    emit(@{@"kind":@"prefill_local_agreement",@"stage":@(name),@"elements":@(s.count),@"max_error":@(s.error),@"max_budget":@(s.budget),@"max_fraction":@(s.fraction),@"guarantee":@"local reference on checked predecessor inputs; no independent composed budget"});return s;
}
static std::vector<double>norm_budget(const Vec&x,const Vec&g,bool reassociates=true){std::vector<double>b(x.size(),0);if(!reassociates)return b;
    for(int t=0;t<M;t++){double sq=0;for(int j=0;j<H;j++)sq+=double(x[t*H+j])*x[t*H+j];sq/=1-H*0x1p-52;double ds=(gamma(H)+gamma(H/32+31))*sq/H,den=sq/H+1e-5;if(!(den>ds))exit(5);double rel=std::sqrt(1+ds/(den-ds))-1+16*U,inv=1/std::sqrt(den-ds);for(int j=0;j<H;j++)b[t*H+j]=std::abs(double(x[t*H+j])*g[j])*inv*(rel+gamma(4))+8.*H*std::numeric_limits<float>::min()*(1+std::abs(double(g[j])))/std::sqrt(1e-5);}return b;
}
static std::vector<double>mm_budget(const Q4&w,const Vec&x,int bk,bool matrices=true){
    std::vector<double>b(size_t(M)*w.n,0);if(!matrices)return b;
    std::vector<double>xx(M),dx(M),ww(w.n),dw(w.n),wh(w.n),xh(M);
    for(int t=0;t<M;t++)for(int j=0;j<w.k;j++){double a=x[size_t(t)*w.k+j],h=float((__fp16)a);if(!std::isfinite(a)||!std::isfinite(h))exit(5);xx[t]+=a*a;xh[t]+=h*h;dx[t]+=(a-h)*(a-h);}
    for(int r=0;r<w.n;r++)for(int j=0;j<w.k;j++){double a=w.weight(r,j),h=float((__fp16)a);if(!std::isfinite(a)||!std::isfinite(h))exit(5);ww[r]+=a*a;wh[r]+=h*h;dw[r]+=(a-h)*(a-h);}
    // Separate operand rounding and the two fp32 accumulation paths. Cauchy
    // bounds are inflated for the binary64 sums before any sqrt is consumed.
    double inflate=1/(1-2*w.k*0x1p-52),gd=gamma(2*w.k+2*(w.k/bk)+4),gr=gamma(w.k);
    for(int t=0;t<M;t++)for(int r=0;r<w.n;r++)b[size_t(t)*w.n+r]=inflate*(std::sqrt(dx[t]*ww[r])+std::sqrt(xh[t]*dw[r])+gr*std::sqrt(xx[t]*ww[r])+gd*std::sqrt(xh[t]*wh[r]))+1e-28;return b;
}
static std::vector<double>attention_budget(const Vec&q,const std::vector<__fp16>&k,const std::vector<__fp16>&v,bool flash=false){std::vector<double>b(M*H);
    parallel(M*32,[&](int th){int t=th/32,h=th%32,len=t+1;double p=0,hp=0,deltaq=0,vm=0;
        for(int j=0;j<=t;j++){double s=0,hs=0,ds=0;for(int d=0;d<64;d++){int i=((h/4)*M+j)*64+d;double a=q[t*H+h*64+d],ah=float((__fp16)a),kv=float(k[i]);if(!std::isfinite(a)||!std::isfinite(kv)||!std::isfinite(float(v[i]))||(flash&&!std::isfinite(ah)))exit(5);s+=std::abs(a*kv);hs+=std::abs(ah*kv);ds+=std::abs((a-ah)*kv);vm=std::max(vm,std::abs(double(float(v[i]))));}p=std::max(p,s);hp=std::max(hp,hs);deltaq=std::max(deltaq,ds);}
        double inflate=1/(1-64*0x1p-52);p*=inflate;hp*=inflate;deltaq*=inflate;
        int carry=flash?(len+31)/32:len;double delta=flash?(gamma(64)*p+gamma(128)*hp+deltaq)*.125:(gamma(64)+gamma(33))*p*.125,score=p*.125*(1+gamma(64))+delta;
        double arithmetic=flash?gamma(4*carry+32+16):gamma(4*carry+16);
        double log=2*delta+8*U*score+2*(carry+4)*8*U+2*arithmetic+2*gamma(len+3);
        if(!std::isfinite(log)||log>.0625||vm*(len+8)>std::numeric_limits<float>::max()/8.||p>std::numeric_limits<float>::max()/8.)exit(5);
        double quant=flash?(0x1p-11+len*0x1p-25):0;
        double bound=vm*(std::expm1(log)+std::exp(log)*quant+2*gamma(2*len+2*carry+10))+64*(2*len+10)*std::numeric_limits<float>::min()*(1+vm);for(int d=0;d<64;d++)b[t*H+h*64+d]=bound;});return b;
}
static Vec floats(const std::vector<__fp16>&x){Vec a(x.size());for(size_t i=0;i<x.size();i++)a[i]=float(x[i]);return a;}
static void check_half(const char*name,const Vec&x,const std::string&dir){auto a=read<__fp16>(dir+"/"+name+".bin");if(x.size()!=a.size())exit(5);for(size_t i=0;i<x.size();i++){__fp16 h=(__fp16)x[i];if(!std::isfinite(float(a[i]))||memcmp(&h,&a[i],2)){fprintf(stderr,"half conversion rejected %s[%zu]\n",name,i);exit(5);}}emit(@{@"kind":@"prefill_exact_cast",@"stage":@(name),@"elements":@(x.size())});}
static void verify(Fixture&f,const std::string&dir,int bk,bool corrupt=false,bool flash=false){
    for(auto item:std::vector<std::pair<std::string,const Q4*>>{{"qkv",&f.base.qkv},{"o",&f.base.o},{"gu",&f.base.gu},{"down",&f.base.down}}){auto path=dir+"/"+item.first+"_dense.bin";if(std::filesystem::exists(path)){auto dense=read<__fp16>(path);auto&w=*item.second;if(dense.size()!=size_t(w.n)*w.k)exit(5);for(int row=0;row<w.n;row++)for(int col=0;col<w.k;col++){__fp16 expected=(__fp16)w.weight(row,col);if(memcmp(&expected,&dense[size_t(col)*w.n+row],2)){fprintf(stderr,"exact dequant mismatch\n");exit(5);}}emit(@{@"kind":@"prefill_exact_dequant",@"stage":@(item.first.c_str()),@"elements":@(dense.size())});}}
    auto get=[&](const char*n){return read<float>(dir+"/"+n+".bin");};
    auto n1=get("norm1");compare("norm1",norm(f.x,f.base.g1),n1,norm_budget(f.x,f.base.g1));check_half("norm1h",n1,dir);
    auto qr=get("qkv_raw");compare("qkv",mm(f.base.qkv,n1),qr,mm_budget(f.base.qkv,n1,bk));
    auto rr=rotary(qr,f.trig);auto q=get("q");compare("rope_q",rr.q,q,std::vector<double>(q.size(),0));auto kc=read<__fp16>(dir+"/kc.bin"),vc=read<__fp16>(dir+"/vc.bin");if(kc.size()!=rr.k.size()||vc.size()!=rr.v.size()||memcmp(kc.data(),rr.k.data(),kc.size()*2)||memcmp(vc.data(),rr.v.data(),vc.size()*2)){fprintf(stderr,"bit-exact cache mismatch\n");exit(5);}compare("cache_k",floats(rr.k),floats(kc),std::vector<double>(kc.size(),0));compare("cache_v",floats(rr.v),floats(vc),std::vector<double>(vc.size(),0));
    auto att=get("attn");compare("attend_prefill",attention(q,kc,vc),att,attention_budget(q,kc,vc,flash));check_half("attnh",att,dir);
    auto o=get("o_raw");compare("o",mm(f.base.o,att),o,mm_budget(f.base.o,att,bk));auto res=get("resid");compare("residual1",residual(o,f.x),res,std::vector<double>(res.size(),0));
    auto n2=get("norm2");compare("norm2",norm(res,f.base.g2),n2,norm_budget(res,f.base.g2));check_half("norm2h",n2,dir);
    auto gu=get("gu_raw");compare("gate_up",mm(f.base.gu,n2),gu,mm_budget(f.base.gu,n2,bk));auto ff=get("ff");for(float x:gu)if(std::abs(x)>80)exit(5);auto fref=silu(gu);std::vector<double>fb(ff.size());for(size_t i=0;i<fb.size();i++)fb[i]=std::abs(double(fref[i]))*32*U+1e-30;compare("silu_up",fref,ff,fb);check_half("ffh",ff,dir);
    auto down=get("down_raw");compare("down",mm(f.base.down,ff),down,mm_budget(f.base.down,ff,bk));auto out=get("out");if(corrupt)out[17]+=.125f;compare("residual2",residual(down,res),out,std::vector<double>(out.size(),0));
}
}
