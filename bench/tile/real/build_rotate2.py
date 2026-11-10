"""Extend only host residency/sample selection, preserving kernels and checks."""
import json
from paths2 import B1, EXPORTS, HERE, RESULTS, ROOT, STAGE, TILE, run
from build_real import replace_once


def tile_source():
    text = (ROOT/'crates/laser-tile/src/layer_driver.mm').read_text()
    text = replace_once(text, 'NSDictionary*plan=[NSJSONSerialization JSONObjectWithData:data options:0 error:&error];',
        'NSArray*paths=[NSJSONSerialization JSONObjectWithData:data options:0 error:&error];'
        'NSMutableArray*plans=[NSMutableArray new];'
        'for(NSString*path in paths){auto image=[NSData dataWithContentsOfFile:path];'
        '[plans addObject:[NSJSONSerialization JSONObjectWithData:image options:0 error:&error]];}'
        'NSDictionary*plan=plans[0];')
    text = replace_once(text, 'NSMutableArray<id<MTLBuffer>>*buffers=[NSMutableArray new];\n    for(NSDictionary*d in decls){',
        'NSMutableArray*sets=[NSMutableArray new];'
        'for(NSDictionary*bankPlan in plans){'
        'NSMutableArray<id<MTLBuffer>>*buffers=[NSMutableArray new];\n'
        'for(NSDictionary*d in bankPlan[@"buffers"]){')
    text = replace_once(text, '    MTLCompileOptions*options=',
        '    [sets addObject:buffers];}\n'
        'NSMutableArray<id<MTLBuffer>>*buffers=sets[0];\n    MTLCompileOptions*options=')
    text = replace_once(text, '    auto run=[&](bool overhead){',
        '    size_t nextBank=0;NSMutableArray*sampleLayers=[NSMutableArray new];\n'
        'auto run=[&](bool overhead){'
        'size_t bank=nextBank++%sets.count;'
        'NSMutableArray<id<MTLBuffer>>*buffers=sets[bank];')
    text = replace_once(text, '        for(bool overhead:{false,true}){',
        '        for(bool overhead:{false}){')
    text = replace_once(text, '            for(int i=0;i<25;i++)',
        '            nextBank=0;[sampleLayers removeAllObjects];\n'
        '            for(int i=0;i<28;i++)')
    text = replace_once(text, 'auto r=run(overhead);samples.push_back',
        '[sampleLayers addObject:@(2+nextBank%sets.count)];auto r=run(overhead);samples.push_back')
    text = text.replace('count()<.25);', 'count()<.25||nextBank%sets.count);')
    text = text.replace('@(samples[12])', '@((samples[13]+samples[14])/2)').replace('@(samples[22])', '@(samples[25])')
    text = replace_once(text, '@"samples_us":g,', '@"samples_us":g,@"sample_layers":sampleLayers,')
    text = replace_once(text, '    for(NSUInteger i=0;i<decls.count;i++)if',
        '    for(NSUInteger bank=0;bank<plans.count;bank++){'
        'NSArray*decls=plans[bank][@"buffers"];NSMutableArray<id<MTLBuffer>>*buffers=sets[bank];'
        'for(NSUInteger i=0;i<decls.count;i++)if')
    text = replace_once(text, '    return 0;\n}}', '    }return 0;\n}}')
    return text


def llama_source():
    text = (B1/'single-llama.mm').read_text()
    text = text.replace('#include "prefill_llama.h"', '#include <memory>')
    start = text.index('    if(argc>1')
    init_start = text.index('    if(argc!=2)', start)
    init_end = text.index('auto timer=tc_install();', init_start)
    init = text[init_start:init_end]
    init = replace_once(init, 'if(argc!=2)return 1;std::string realdir=argv[1];', '')
    init = replace_once(init, 'auto backend=ggml_backend_metal_init();if(!backend)return 2;', '')
    init = init.replace('return 7;', 'exit(7);').replace('return 3;', 'exit(3);')
    fields = 'ctx,allocation,graph,n1,qr,att,res,n2,ff,out,kc,vc'.split(',')
    validation_start = text.index('    NSMutableDictionary*result=')
    validation_end = text.index('    NSMutableArray*c=', validation_start)
    validation = text[validation_start:validation_end]
    validation = replace_once(validation,
        'NSMutableDictionary*result=[measure(run)mutableCopy];NSMutableDictionary*valid=',
        'NSMutableDictionary*valid=')
    validation = validation.replace('return 5;', 'exit(5);')
    prefix = text[:text.index('int main(')]
    # Local names in the copied initializer and validation remain unchanged.
    builder = '''
struct Bank {
    Fixture f;
    ggml_context *ctx;
    ggml_backend_buffer_t allocation;
    ggml_cgraph *graph;
    ggml_tensor *n1,*qr,*att,*res,*n2,*ff,*out,*kc,*vc;
    std::string realdir;
    Bank(ggml_backend_t backend, std::string realdir): realdir(realdir) {
'''+init.replace('Fixture f;', '')+'\n'
    for name in fields:
        builder += f'        this->{name}={name};\n'
    builder += '''    }
    void validate() {
'''+validation+'''
        emit(@{@"kind":@"llama_bank_validation",@"fixture":@(realdir.c_str()),@"validation":valid});
    }
    ~Bank(){ggml_backend_buffer_free(allocation);ggml_free(ctx);}
};
int main(int argc,char **argv){@autoreleasepool{
    if(argc!=3)return 1;
    auto backend=ggml_backend_metal_init();if(!backend)return 2;
    std::vector<std::unique_ptr<Bank>> banks;
    int count=std::string(argv[2])=="rotating"?14:1;
    for(int i=0;i<count;i++)banks.emplace_back(new Bank(backend,std::string(argv[1])+"/"+std::to_string(i+2)));
    auto timer=tc_install();std::vector<int>counts;std::vector<double>sums;
    int next=0;NSMutableArray*layers=[NSMutableArray new];
    auto run=[&](){
        int index=next++%count;auto &b=*banks[index];
        tc_begin(timer);auto start=std::chrono::steady_clock::now();
        auto status=ggml_backend_graph_compute(backend,b.graph);ggml_backend_synchronize(backend);
        auto stop=std::chrono::steady_clock::now();if(status!=GGML_STATUS_SUCCESS)exit(3);
        double times[2];int n=tc_end(timer,times);if(n<=0)exit(4);
        counts.push_back(n);sums.push_back(times[0]*1e6);[layers addObject:@(index+2)];
        return Span{times[1]*1e6,std::chrono::duration<double,std::micro>(stop-start).count()};
    };
    auto start=std::chrono::steady_clock::now();int warm=0;
    do{@autoreleasepool{run();}warm++;}while(warm<5||std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count()<.25||next%count);
    counts.clear();sums.clear();[layers removeAllObjects];next=0;
    NSMutableArray*gpu=[NSMutableArray new],*host=[NSMutableArray new];
    auto before=load();
    for(int i=0;i<28;i++){@autoreleasepool{auto r=run();[gpu addObject:@(r.gpu)];[host addObject:@(r.host)];}}
    NSMutableArray*c=[NSMutableArray new],*ds=[NSMutableArray new];
    for(size_t i=0;i<counts.size();i++){[c addObject:@(counts[i])];[ds addObject:@(sums[i])];}
    emit(@{@"kind":@"llama_layer",@"samples_us":gpu,@"host_samples_us":host,
           @"device_sum_samples_us":ds,@"command_buffer_counts":c,@"sample_layers":layers,
           @"warmup":@(warm),@"runs":@28,@"warmup_min_seconds":@.25,
           @"activation_dtype":@"fp32; fp16 KV",@"weight_dtype":@"Q4_0",
           @"load_before":before,@"load_after":load(),@"unofficial":@YES});
    for(auto &b:banks)b->validate();
    banks.clear();tc_uninstall(timer);ggml_backend_free(backend);
}}
'''
    return prefix+builder


def main():
    common = ['xcrun', 'clang++', '-std=c++17', '-O3', '-ffp-contract=off', '-fobjc-arc']
    frameworks = ['-framework', 'Foundation', '-framework', 'Metal']
    tile = B1/'rotate-tile.mm'
    tile.write_text(tile_source())
    run(common+[tile, *frameworks, '-o', B1/'rotate-tile'], RESULTS/'rotate-tile-build.log')
    llama = B1/'rotate-llama.mm'
    llama.write_text(llama_source())
    objects = [next((TILE/'.build/llama').glob(str(i)+'-*.o')) for i in range(30)]
    includes = ['-I'+str(ROOT/'bench/tile'), '-I'+str(HERE), '-I'+str(STAGE/'llama.cpp/ggml/include')]
    run(common+includes+[llama, *objects, TILE/'.build/metal-timestamps.dylib', *frameworks,
                         '-framework', 'MetalKit', '-framework', 'Accelerate', '-o', B1/'rotate-llama'],
        RESULTS/'rotate-llama-build.log')
    for regime, layers in [('repeated', [2]), ('rotating', range(2, 16))]:
        paths = [str(EXPORTS/str(layer)/'plan.json') for layer in layers]
        (B1/(regime+'-plans.json')).write_text(json.dumps(paths)+'\n')
    # All layers use the exact same compiler-emitted kernels and binding shape.
    for layer in range(3, 16):
        for i in range(6):
            assert (EXPORTS/str(layer)/f'stage-{i}.metal').read_bytes() == (EXPORTS/'2'/f'stage-{i}.metal').read_bytes()


if __name__ == '__main__':
    main()
