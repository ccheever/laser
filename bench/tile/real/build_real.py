"""Build a real-input variant of the existing pinned GGML benchmark graph.

Changes are input loading, model RoPE factors/base, and output capture only.
The generated source and exact build commands are retained outside git.
"""
from pathlib import Path
from protocol import HERE, ROOT, STAGE, TILE, run


def replace_once(text, before, after):
    if text.count(before)!=1:
        raise RuntimeError('Pinned harness source changed: '+before)
    return text.replace(before,after)


def main():
    build=TILE/'.build'
    include=['-I'+str(ROOT/'bench/tile'),'-I'+str(HERE)]
    common=['xcrun','clang++','-std=c++17','-O3','-ffp-contract=off','-fobjc-arc']
    frameworks=['-framework','Foundation','-framework','Metal']
    run(common+include+[HERE/'real_reference.mm',*frameworks,'-o',build/'real-reference'],HERE/'results/build-real-reference.log')
    text=(ROOT/'bench/tile/decode_llama.mm').read_text()
    text=replace_once(text,'#include "decode_reference.h"','#include "real_fixture.h"')
    text=replace_once(text,'Fixture f;f.reference();', 'if(argc!=2)return 1;std::string realdir=argv[1];Fixture f;real_layer::load(f,realdir);real_layer::reference(f,real_layer::trig(realdir));')
    text=replace_once(text,'auto x=ggml_new_tensor_2d', 'auto factors=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,32);auto x=ggml_new_tensor_2d')
    text=replace_once(text,'pos,nullptr,D,GGML_ROPE_TYPE_NEOX,L,10000,', 'pos,factors,D,GGML_ROPE_TYPE_NEOX,L,500000,')
    text=replace_once(text,'auto timer=tc_install();', 'Vec freqs(32);real_layer::read_into(realdir+"/rope-factors.f32",freqs);ggml_backend_tensor_set(factors,freqs.data(),0,128);auto timer=tc_install();')
    text=replace_once(text,'auto values=get(item.second);auto check_result=', 'auto values=get(item.second);write(realdir+"/llama-"+item.first+".f32",values);auto check_result=')
    source=build/'real-llama.mm'
    source.write_text(text)
    objects=[next((build/'llama').glob(str(i)+'-*.o')) for i in range(30)]
    includes=include+['-I'+str(STAGE/'llama.cpp/ggml/include')]
    run(common+includes+[source,*objects,build/'metal-timestamps.dylib',*frameworks,
                       '-framework','MetalKit','-framework','Accelerate','-o',build/'real-llama'],HERE/'results/build-real-llama.log')


if __name__=='__main__':main()
