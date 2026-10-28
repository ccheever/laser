// @ref LLP 0010#53-what-the-meaning-covers-and-floats — ascending fp32 CPU meaning.
#pragma once
#include <array>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <filesystem>

namespace decode {
constexpr int H=2048,F=8192,D=64,QH=32,KH=8,L=1024,POS=L-1;
constexpr float EPS=1e-5f;
using Vec=std::vector<float>;
struct Random {
    uint32_t state=0xcafef00d;
    uint32_t next(){state^=state<<13;state^=state>>17;state^=state<<5;return state;}
    float halfval(float scale=1){return float((__fp16)((int(next()%20001)-10000)/16384.f*scale));}
};
struct Q4 {
    int n,k;std::vector<uint8_t> bytes;
    Q4(int n,int k,Random&r,bool layer=false):n(n),k(k),bytes(size_t(n)*(k/32)*18){
        for(size_t b=0;b<bytes.size()/18;b++){
            float s=layer?(0.002f+float(r.next()%10001)/10001.f*.003f)*(k==F?.5f:1.f):float(r.next()%10001+1)/65536.f;
            __fp16 d=(__fp16)s;memcpy(bytes.data()+18*b,&d,2);
            for(int j=0;j<16;j++)bytes[18*b+2+j]=uint8_t(r.next());
        }
    }
    float weight(int row,int col)const{
        size_t b=(size_t(row)*(k/32)+col/32)*18;__fp16 d;memcpy(&d,bytes.data()+b,2);
        auto q=bytes[b+2+col%16];return float(d)*int((col%32<16?q&15:q>>4)-8);
    }
    Vec mv(const Vec&x,int start=0,int count=-1)const{
        if(count<0)count=n-start;Vec y(count);
        for(int row=0;row<count;row++){float sum=0;for(int col=0;col<k;col++)sum=std::fma(weight(start+row,col),x[col],sum);y[row]=sum;}return y;
    }
};
static Vec norm(const Vec&x,const Vec&gain){
    float sum=0;for(float v:x)sum=std::fma(v,v,sum);float scale=1/std::sqrt(sum/x.size()+EPS);
    Vec y(x.size());for(size_t i=0;i<x.size();i++)y[i]=(x[i]*scale)*gain[i];return y;
}
static void rope(Vec&x,int heads){
    for(int h=0;h<heads;h++)for(int i=0;i<D/2;i++){
        float theta=POS*std::pow(10000.f,-float(2*i)/D),cs=std::cos(theta),sn=std::sin(theta);
        float a=x[h*D+i],b=x[h*D+i+D/2];x[h*D+i]=a*cs-b*sn;x[h*D+i+D/2]=a*sn+b*cs;
    }
}
static Vec attention_reference(const Vec&q,const std::vector<__fp16>&keys,const std::vector<__fp16>&vals){
    Vec att(H);
    for(int h=0;h<QH;h++){
        Vec scores(L);float maxv=-INFINITY;
        for(int t=0;t<L;t++){float s=0;for(int i=0;i<D;i++)s=std::fma(q[h*D+i],float(keys[((h/4)*L+t)*D+i]),s);scores[t]=s*.125f;maxv=std::max(maxv,scores[t]);}
        float denom=0;for(int t=0;t<L;t++){scores[t]=std::exp(scores[t]-maxv);denom+=scores[t];}
        for(int i=0;i<D;i++){float sum=0;for(int t=0;t<L;t++)sum=std::fma(scores[t]/denom,float(vals[((h/4)*L+t)*D+i]),sum);att[h*D+i]=sum;}
    }
    return att;
}
struct Fixture {
    Random rng;Q4 qkv,o,gu,down;Vec x,g1,g2;std::vector<__fp16>kc,vc;
    std::map<std::string,Vec>gold;
    Fixture():qkv(H+2*KH*D,H,rng,true),o(H,H,rng,true),gu(2*F,H,rng,true),down(H,F,rng,true),x(H),g1(H),g2(H),kc(KH*L*D),vc(KH*L*D){
        for(int i=0;i<H;i++){x[i]=rng.halfval();g1[i]=float((__fp16)(1+.2f*rng.halfval()));g2[i]=float((__fp16)(1+.2f*rng.halfval()));}
        for(size_t i=0;i<kc.size();i++){kc[i]=(__fp16)rng.halfval();vc[i]=(__fp16)rng.halfval();}
    }
    void reference(){
        gold["norm1"]=norm(x,g1);auto y=qkv.mv(gold["norm1"]);Vec q(y.begin(),y.begin()+H),k(y.begin()+H,y.begin()+H+KH*D),v(y.begin()+H+KH*D,y.end());
        gold["q_raw"]=q;gold["k_raw"]=k;gold["v_raw"]=v;rope(q,QH);rope(k,KH);gold["q"]=q;gold["k"]=k;gold["v"]=v;
        auto keys=kc,vals=vc;for(int h=0;h<KH;h++)for(int i=0;i<D;i++){keys[(h*L+POS)*D+i]=(__fp16)k[h*D+i];vals[(h*L+POS)*D+i]=(__fp16)v[h*D+i];}
        auto att=attention_reference(q,keys,vals);
        gold["attn"]=att;auto resid=o.mv(att);for(int i=0;i<H;i++)resid[i]+=x[i];gold["resid"]=resid;
        gold["norm2"]=norm(resid,g2);auto both=gu.mv(gold["norm2"]);Vec ff(F);
        for(int i=0;i<F;i++)ff[i]=(both[i]/(1+std::exp(-both[i])))*both[F+i];gold["ff"]=ff;
        auto output=down.mv(ff);for(int i=0;i<H;i++)output[i]+=resid[i];gold["out"]=output;
    }
};
static NSDictionary*check(const float*got,const Vec&ref,double atol=.002,double rtol=.0005){
    double worst=0,rms=0,scaled=0;int fails=0;
    for(size_t i=0;i<ref.size();i++){
        double e=std::abs(double(got[i])-ref[i]);worst=std::max(worst,e);rms+=e*e;scaled=std::max(scaled,e/(atol+rtol*std::abs(ref[i])));
        if(!std::isfinite(got[i])||!std::isfinite(ref[i])||e>atol+rtol*std::abs(ref[i]))fails++;
    }
    return @{@"max_abs_error":@(worst),@"rms_error":@(std::sqrt(rms/ref.size())),@"max_envelope_fraction":@(scaled),@"failures":@(fails),@"checked_elements":@(ref.size()),
             @"atol":@(atol),@"rtol":@(rtol),@"reference":@"all outputs; ascending K fp32 std::fma, exact fp32 q4b32 dequantization"};
}
static void require(NSDictionary*v){if([v[@"failures"]intValue]){emit(@{@"kind":@"validation_failure",@"validation":v});exit(5);}}
template<class T>static void write(const std::string&path,const std::vector<T>&v){std::ofstream f(path,std::ios::binary);f.write((const char*)v.data(),v.size()*sizeof(T));if(!f)exit(7);}
static void save_fixture(const Fixture&f,const std::string&dir){
    std::filesystem::create_directories(dir);write(dir+"/x.f32",f.x);write(dir+"/g1.f32",f.g1);write(dir+"/g2.f32",f.g2);write(dir+"/kc.f16",f.kc);write(dir+"/vc.f16",f.vc);
    for(auto item:std::vector<std::pair<std::string,const Q4*>>{{"qkv",&f.qkv},{"o",&f.o},{"gu",&f.gu},{"down",&f.down}}){
        write(dir+"/"+item.first+".q4",item.second->bytes);
        // MLX affine Q4 uses consecutive groups of eight nibbles in each uint32.
        auto&w=*item.second;size_t blocks=w.bytes.size()/18;std::vector<uint32_t>packed(blocks*4);std::vector<__fp16>scales(blocks),biases(blocks);
        for(size_t b=0;b<blocks;b++){
            __fp16 d;memcpy(&d,w.bytes.data()+18*b,2);scales[b]=d;biases[b]=(__fp16)(-8*float(d));
            for(int g=0;g<4;g++){uint32_t word=0;for(int j=0;j<8;j++){int c=g*8+j;auto qs=w.bytes[b*18+2+c%16];word|=uint32_t(c<16?qs&15:qs>>4)<<(4*j);}packed[b*4+g]=word;}
        }
        write(dir+"/"+item.first+".packed.u32",packed);write(dir+"/"+item.first+".scales.f16",scales);write(dir+"/"+item.first+".biases.f16",biases);
    }
    Vec trig(64);for(int j=0;j<32;j++){float theta=POS*std::pow(10000.f,-float(2*j)/64);trig[j]=std::cos(theta);trig[32+j]=std::sin(theta);}write(dir+"/trig.f32",trig);
    for(auto&kv:f.gold)write(dir+"/gold-"+kv.first+".f32",kv.second);
}
}
