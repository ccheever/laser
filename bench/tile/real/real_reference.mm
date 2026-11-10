#include "decode_common.h"
#include "real_fixture.h"
int main(int argc,char**argv){
    if(argc!=2)return 1;
    decode::Fixture f;real_layer::load(f,argv[1]);auto trig=real_layer::trig(argv[1]);
    real_layer::reference(f,trig);
    for(auto&kv:f.gold)decode::write(std::string(argv[1])+"/gold-"+kv.first+".f32",kv.second);
    emit(@{@"kind":@"real_reference",@"layer":@2,@"position":@1023,@"rope_theta":@500000});
}
