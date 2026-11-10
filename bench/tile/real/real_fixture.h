// @ref LLP 0010#575-the-bar — real weights and incumbent-captured layer input.
#pragma once
#include "decode_reference.h"
namespace real_layer {
template<class T>static void read_into(const std::string&path,std::vector<T>&v){
    std::ifstream f(path,std::ios::binary|std::ios::ate);
    if(!f||f.tellg()!=std::streamoff(v.size()*sizeof(T)))throw std::runtime_error("exact input bytes: "+path);
    f.seekg(0);f.read(reinterpret_cast<char*>(v.data()),v.size()*sizeof(T));
    if(!f)throw std::runtime_error("input read: "+path);
}
static decode::Vec trig(const std::string&dir){decode::Vec v(64);read_into(dir+"/trig.f32",v);return v;}
static void load(decode::Fixture&f,const std::string&dir){
    for(auto item:std::vector<std::pair<std::string,decode::Vec*>>{{"x",&f.x},{"g1",&f.g1},{"g2",&f.g2}})read_into(dir+"/"+item.first+".f32",*item.second);
    read_into(dir+"/kc.f16",f.kc);read_into(dir+"/vc.f16",f.vc);
    for(auto item:std::vector<std::pair<std::string,decode::Q4*>>{{"qkv",&f.qkv},{"o",&f.o},{"gu",&f.gu},{"down",&f.down}})read_into(dir+"/"+item.first+".q4",item.second->bytes);
}
static void reference(decode::Fixture&f,const decode::Vec&trig){
    using namespace decode;
    f.gold["norm1"]=norm(f.x,f.g1);auto y=f.qkv.mv(f.gold["norm1"]);
    Vec q(y.begin(),y.begin()+H),k(y.begin()+H,y.begin()+H+KH*D),v(y.begin()+H+KH*D,y.end());
    f.gold["q_raw"]=q;f.gold["k_raw"]=k;f.gold["v_raw"]=v;
    auto rotate=[&](Vec&x,int heads){for(int h=0;h<heads;h++)for(int j=0;j<32;j++){
        float a=x[h*64+j],b=x[h*64+j+32],cs=trig[j],sn=trig[j+32];
        x[h*64+j]=a*cs-b*sn;x[h*64+j+32]=a*sn+b*cs;}};
    rotate(q,QH);rotate(k,KH);f.gold["q"]=q;f.gold["k"]=k;f.gold["v"]=v;
    auto keys=f.kc,vals=f.vc;
    for(int h=0;h<KH;h++)for(int j=0;j<D;j++){
        keys[(h*L+POS)*D+j]=(__fp16)k[h*D+j];vals[(h*L+POS)*D+j]=(__fp16)v[h*D+j];}
    auto att=attention_reference(q,keys,vals);f.gold["attn"]=att;
    auto res=f.o.mv(att);for(int i=0;i<H;i++)res[i]+=f.x[i];f.gold["resid"]=res;
    f.gold["norm2"]=norm(res,f.g2);auto gu=f.gu.mv(f.gold["norm2"]);Vec ff(F);
    for(int i=0;i<F;i++)ff[i]=(gu[i]/(1+std::exp(-gu[i])))*gu[F+i];f.gold["ff"]=ff;
    auto out=f.down.mv(ff);for(int i=0;i<H;i++)out[i]+=res[i];f.gold["out"]=out;
}
}
