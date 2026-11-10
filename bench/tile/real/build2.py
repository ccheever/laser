"""New builds only; pinned baseline graphs and unchanged checked tile exports."""
import argparse
import os
from paths2 import B1, EXPORTS, FIXTURES, HERE, RESULTS, ROOT, STAGE, TILE, run
from build_real import replace_once


def build():
    common = ['xcrun', 'clang++', '-std=c++17', '-O3', '-ffp-contract=off', '-fobjc-arc',
              '-I'+str(ROOT/'bench/tile'), '-I'+str(HERE)]
    frameworks = ['-framework', 'Foundation', '-framework', 'Metal']
    run(common+[HERE/'real_reference.mm', *frameworks, '-o', B1/'reference'], RESULTS/'reference-build.log')
    text = (ROOT/'bench/tile/decode_llama.mm').read_text()
    text = replace_once(text, '#include "decode_reference.h"', '#include "real_fixture.h"')
    text = replace_once(text, 'Fixture f;f.reference();',
                        'if(argc!=2)return 1;std::string realdir=argv[1];Fixture f;real_layer::load(f,realdir);real_layer::reference(f,real_layer::trig(realdir));')
    text = replace_once(text, 'auto x=ggml_new_tensor_2d',
                        'auto factors=ggml_new_tensor_1d(ctx,GGML_TYPE_F32,32);auto x=ggml_new_tensor_2d')
    text = replace_once(text, 'pos,nullptr,D,GGML_ROPE_TYPE_NEOX,L,10000,',
                        'pos,factors,D,GGML_ROPE_TYPE_NEOX,L,500000,')
    text = replace_once(text, 'auto timer=tc_install();',
                        'Vec freqs(32);real_layer::read_into(realdir+"/rope-factors.f32",freqs);ggml_backend_tensor_set(factors,freqs.data(),0,128);auto timer=tc_install();')
    text = replace_once(text, 'auto values=get(item.second);auto check_result=',
                        'auto values=get(item.second);write(realdir+"/llama-"+item.first+".f32",values);auto check_result=')
    source = B1/'single-llama.mm'
    source.write_text(text)
    objects = [next((TILE/'.build/llama').glob(str(i)+'-*.o')) for i in range(30)]
    includes = ['-I'+str(STAGE/'llama.cpp/ggml/include')]
    run(common+includes+[source, *objects, TILE/'.build/metal-timestamps.dylib', *frameworks,
                        '-framework', 'MetalKit', '-framework', 'Accelerate', '-o', B1/'single-llama'],
        RESULTS/'single-llama-build.log')
    for name in ('ggml-common.h', 'ggml-metal.metal', 'ggml-metal-impl.h'):
        (B1/name).write_bytes((TILE/'.build'/name).read_bytes())


def export(layers):
    env = dict(os.environ, CARGO_TARGET_DIR=str(STAGE/'target'))
    for layer in layers:
        run([B1/'reference', FIXTURES/str(layer)], RESULTS/f'reference-{layer}.log', env=env)
        run([STAGE/'target/release/examples/layer_export', FIXTURES/str(layer), EXPORTS/str(layer)],
            RESULTS/f'export-{layer}.log', env=env)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--export', nargs='*', type=int, default=[2])
    args = parser.parse_args()
    build()
    export(args.export)
