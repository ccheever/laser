#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <dispatch/dispatch.h>
#include "cpu.hpp"
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstring>
#include <limits>
#include <numeric>
#include <random>
#include <stdexcept>
#include <string>

static double now_ns() {
    return std::chrono::duration<double,std::nano>(std::chrono::steady_clock::now().time_since_epoch()).count();
}
static void require(bool value, const char* message) {
    if (!value) throw std::runtime_error(message);
}
static void emit(NSDictionary* record) {
    NSError* error = nil;
    NSData* data = [NSJSONSerialization dataWithJSONObject:record options:NSJSONWritingSortedKeys error:&error];
    if (!data) throw std::runtime_error([[error description] UTF8String]);
    fwrite(data.bytes,1,data.length,stdout);
    fputc('\n',stdout);
    fflush(stdout);
}
static NSString* str(const std::string& s) { return [NSString stringWithUTF8String:s.c_str()]; }
static uint32_t bits(float x) { uint32_t value; memcpy(&value,&x,4); return value; }

struct Sample {
    double wall_ns = 0, gpu_ns = 0;
    uint64_t bytes = 0;
    unsigned launches = 0, submissions = 0;
};
struct Shape { uint32_t width, count; };

struct Metal {
    id<MTLDevice> device;
    id<MTLCommandQueue> queue;
    NSMutableDictionary<NSString*,id<MTLComputePipelineState>>* pipelines;
    explicit Metal(NSString* shader_path) {
        device = MTLCreateSystemDefaultDevice();
        require(device != nil,"No Metal device");
        queue = [device newCommandQueue];
        require(queue != nil,"No Metal command queue");
        NSError* error = nil;
        NSString* source = [NSString stringWithContentsOfFile:shader_path encoding:NSUTF8StringEncoding error:&error];
        require(source != nil,"Cannot read kernels");
        auto options = [MTLCompileOptions new];
        options.mathMode = MTLMathModeSafe;
        options.mathFloatingPointFunctions = MTLMathFloatingPointFunctionsPrecise;
        double start = now_ns();
        id<MTLLibrary> library = [device newLibraryWithSource:source options:options error:&error];
        if (!library) throw std::runtime_error([[error description] UTF8String]);
        double library_ns = now_ns()-start;
        pipelines = [NSMutableDictionary new];
        NSMutableDictionary* times = [NSMutableDictionary new];
        for (NSString* name in @[@"resize_stage",@"color_stage",@"composite_stage",@"fused",@"fused_wrong",
                                 @"reduce_tree",@"reduce_ordered",@"checked_map"]) {
            start = now_ns();
            id<MTLComputePipelineState> pipe = [device newComputePipelineStateWithFunction:[library newFunctionWithName:name] error:&error];
            if (!pipe) throw std::runtime_error([[error description] UTF8String]);
            require(pipe.maxTotalThreadsPerThreadgroup >= 256,"Workgroup unsupported");
            pipelines[name] = pipe;
            times[name] = @(now_ns()-start);
        }
        emit(@{@"type":@"device",@"name":device.name,@"unified_memory":@(device.hasUnifiedMemory),
               @"library_compile_ns":@(library_ns),@"pipeline_compile_ns":times,
               @"math_mode":@"safe",@"math_functions":@"precise",
               @"cpu_processor_count":@([NSProcessInfo processInfo].processorCount),
               @"recommended_working_set_bytes":@(device.recommendedMaxWorkingSetSize),
               @"thermal_state":@([NSProcessInfo processInfo].thermalState)});
    }
    id<MTLBuffer> buffer(size_t bytes, bool priv = false) {
        auto result = [device newBufferWithLength:std::max(size_t(4),bytes)
                                          options:priv ? MTLResourceStorageModePrivate : MTLResourceStorageModeShared];
        require(result != nil,"Buffer allocation failed");
        return result;
    }
    void copy(id<MTLCommandBuffer> cb, id<MTLBuffer> src, id<MTLBuffer> dst, size_t bytes) {
        if (!bytes) return;
        auto blit = [cb blitCommandEncoder];
        [blit copyFromBuffer:src sourceOffset:0 toBuffer:dst destinationOffset:0 size:bytes];
        [blit endEncoding];
    }
    void encode(id<MTLCommandBuffer> cb, NSString* name, id<MTLBuffer> in, id<MTLBuffer> out, Shape shape) {
        if (!shape.count) return;
        auto e = [cb computeCommandEncoder];
        [e setComputePipelineState:pipelines[name]];
        [e setBuffer:in offset:0 atIndex:0];
        [e setBuffer:out offset:0 atIndex:1];
        [e setBytes:&shape length:sizeof(shape) atIndex:2];
        [e dispatchThreadgroups:MTLSizeMake((shape.count+255)/256,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];
        [e endEncoding];
    }
    void finish(id<MTLCommandBuffer> cb, Sample* sample = nullptr) {
        [cb commit];
        [cb waitUntilCompleted];
        if (cb.status != MTLCommandBufferStatusCompleted)
            throw std::runtime_error([[cb.error description] UTF8String]);
        if (sample) {
            sample->submissions++;
            sample->gpu_ns += (cb.GPUEndTime-cb.GPUStartTime)*1e9;
        }
    }
};

struct Image {
    uint32_t w, h, n;
    id<MTLBuffer> input, output, host_mid, private_input, a, b, private_output;
    std::vector<uint32_t> expected, cpu_output;
    Image(Metal& m, uint32_t width, uint32_t height) : w(width),h(height),n(w*h),expected(n),cpu_output(n) {
        input = m.buffer(size_t(n)*16); output = m.buffer(size_t(n)*4); host_mid = m.buffer(size_t(n)*4);
        private_input = m.buffer(size_t(n)*16,true);
        a = m.buffer(size_t(n)*4,true); b = m.buffer(size_t(n)*4,true); private_output = m.buffer(size_t(n)*4,true);
    }
    void prepare(Metal& m) {
        reference((const uint32_t*)input.contents,expected.data(),w,h);
        auto cb = [m.queue commandBuffer];
        m.copy(cb,input,private_input,size_t(n)*16);
        m.finish(cb);
    }
};

static const std::vector<std::string> arms() {
    return {"cpu_auto_1","cpu_auto_4","cpu_auto_all","gpu_shared_fused","gpu_private_fused",
            "gpu_private_stages","gpu_roundtrip_stages","gpu_resident_fused","gpu_resident_stages"};
}

static Sample run_arm(Metal& m, Image& image, const std::string& arm) {
    Sample s;
    Shape shape{image.w,image.n};
    double start = now_ns();
    if (arm == "cpu_auto_1") {
        fused_rows((const uint32_t*)image.input.contents,image.cpu_output.data(),image.w,0,image.h);
    } else if (arm == "cpu_auto_4" || arm == "cpu_auto_all") {
        const uint32_t* in = (const uint32_t*)image.input.contents;
        uint32_t* out = image.cpu_output.data();
        uint32_t w=image.w, h=image.h;
        size_t workers=arm == "cpu_auto_4" ? 4 : [NSProcessInfo processInfo].processorCount;
        dispatch_apply(workers,dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^(size_t k) {
            fused_rows(in,out,w,h*k/workers,h*(k+1)/workers);
        });
    } else if (arm == "gpu_roundtrip_stages") {
        NSArray* names = @[@"resize_stage",@"color_stage",@"composite_stage"];
        for (unsigned stage=0; stage<3; ++stage) {
            auto cb = [m.queue commandBuffer];
            id<MTLBuffer> src = stage == 0 ? image.input : image.host_mid;
            id<MTLBuffer> dst = stage == 2 ? image.output : image.host_mid;
            size_t in_bytes = size_t(image.n)*(stage == 0 ? 16 : 4);
            id<MTLBuffer> private_src = stage == 0 ? image.private_input : image.a;
            m.copy(cb,src,private_src,in_bytes);
            m.encode(cb,names[stage],private_src,image.private_output,shape);
            m.copy(cb,image.private_output,dst,size_t(image.n)*4);
            m.finish(cb,&s);
            s.bytes += in_bytes+size_t(image.n)*4;
        }
        s.launches = image.n ? 3 : 0;
    } else {
        bool shared = arm == "gpu_shared_fused";
        bool resident = arm.find("resident") != std::string::npos;
        bool stages = arm.find("stages") != std::string::npos;
        auto cb = [m.queue commandBuffer];
        if (!shared && !resident) { m.copy(cb,image.input,image.private_input,size_t(image.n)*16); s.bytes+=size_t(image.n)*16; }
        id<MTLBuffer> in = shared ? image.input : image.private_input;
        id<MTLBuffer> out = shared ? image.output : image.private_output;
        if (stages) {
            m.encode(cb,@"resize_stage",in,image.a,shape);
            m.encode(cb,@"color_stage",image.a,image.b,shape);
            m.encode(cb,@"composite_stage",image.b,out,shape);
        } else {
            m.encode(cb,@"fused",in,out,shape);
        }
        if (!shared && !resident) { m.copy(cb,out,image.output,size_t(image.n)*4); s.bytes+=size_t(image.n)*4; }
        m.finish(cb,&s);
        s.launches = image.n ? (stages ? 3 : 1) : 0;
    }
    s.wall_ns = now_ns()-start;
    return s;
}

static bool validate(Metal& m, Image& image, const std::string& arm) {
    if (arm.find("resident") != std::string::npos) {
        auto cb = [m.queue commandBuffer];
        m.copy(cb,image.private_output,image.output,size_t(image.n)*4);
        m.finish(cb);
    }
    const uint32_t* got = arm.find("cpu_") == 0 ? image.cpu_output.data() : (const uint32_t*)image.output.contents;
    return std::equal(image.expected.begin(),image.expected.end(),got);
}

static void fixtures(Metal& m, NSString* path) {
    NSData* data = [NSData dataWithContentsOfFile:path];
    require(data != nil,"Missing fixtures");
    NSDictionary* root = [NSJSONSerialization JSONObjectWithData:data options:0 error:nullptr];
    require(root != nil,"Bad fixtures JSON");
    unsigned checks = 0;
    bool mutant_detected = false;
    for (NSDictionary* fixture in root[@"cases"]) {
        Image im(m,[fixture[@"width"] unsignedIntValue],[fixture[@"height"] unsignedIntValue]);
        NSArray* input = fixture[@"input"], *expected = fixture[@"expected"];
        require(input.count == size_t(im.n)*4 && expected.count == im.n,"Bad fixture dimensions");
        for (size_t i=0;i<input.count;++i) ((uint32_t*)im.input.contents)[i] = [input[i] unsignedIntValue];
        im.prepare(m);
        for (size_t i=0;i<im.n;++i) require(im.expected[i] == [expected[i] unsignedIntValue],"Scalar reference disagrees with Python fixture");
        for (const auto& arm : arms()) {
            run_arm(m,im,arm);
            require(validate(m,im,arm),"Fixture mismatch"); ++checks;
        }
        auto cb = [m.queue commandBuffer];
        m.encode(cb,@"fused_wrong",im.input,im.output,Shape{im.w,im.n}); m.finish(cb);
        if (!std::equal(im.expected.begin(),im.expected.end(),(uint32_t*)im.output.contents)) mutant_detected=true;
    }
    require(mutant_detected,"Color mutation was not detected");
    emit(@{@"type":@"fixtures",@"checks":@(checks),@"cases":@([root[@"cases"] count]),
           @"wrong_coefficient_detected":@(mutant_detected),@"passed":@YES});
}

static float gpu_sum(Metal& m, const std::vector<float>& values, bool ordered) {
    uint32_t n=(uint32_t)values.size();
    auto a=m.buffer(std::max(size_t(1),values.size())*4), b=m.buffer(std::max(size_t(1),(values.size()+255)/256)*4);
    if (n) memcpy(a.contents,values.data(),n*4);
    auto cb=[m.queue commandBuffer];
    do {
        auto e=[cb computeCommandEncoder];
        [e setComputePipelineState:m.pipelines[ordered ? @"reduce_ordered" : @"reduce_tree"]];
        [e setBuffer:a offset:0 atIndex:0]; [e setBuffer:b offset:0 atIndex:1]; [e setBytes:&n length:4 atIndex:2];
        uint32_t groups=ordered ? 1 : std::max(1u,(n+255)/256);
        [e dispatchThreadgroups:MTLSizeMake(groups,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];
        [e endEncoding];
        n=groups; std::swap(a,b);
    } while (n>1);
    m.finish(cb);
    return *(float*)a.contents;
}

static void numerical(Metal& m) {
    unsigned equal=0, different=0;
    for (uint32_t count : {0,1,3,4,255,256,257,1003,4097}) {
        for (unsigned pattern=0;pattern<2;++pattern) {
            std::vector<float> values(count);
            for (uint32_t i=0;i<count;++i) {
                const float cancellation[]={1e20f,1.0f,-1e20f,1.0f};
                values[i]=pattern ? cancellation[i%4] : float(int((i*37)%1009)-504)*0.125f;
            }
            float cpu_order=ordered_sum(values),cpu_tree=tree_sum(values);
            float gpu_order=gpu_sum(m,values,true),gpu_tree=gpu_sum(m,values,false);
            require(bits(cpu_order)==bits(gpu_order),"Ordered reduction mismatch");
            require(bits(cpu_tree)==bits(gpu_tree),"Fixed-tree reduction mismatch");
            equal+=2; different+=bits(cpu_order)!=bits(cpu_tree);
            emit(@{@"type":@"reduction",@"count":@(count),@"pattern":@(pattern),
                   @"cpu_order_bits":@(bits(cpu_order)),@"gpu_order_bits":@(bits(gpu_order)),
                   @"cpu_tree_bits":@(bits(cpu_tree)),@"gpu_tree_bits":@(bits(gpu_tree))});
        }
    }
    require(different>0,"Order/tree counterexample missing");
    const std::vector<std::pair<std::string,std::vector<float>>> special={
        {"subnormal",{std::numeric_limits<float>::denorm_min(),std::numeric_limits<float>::denorm_min()}},
        {"signed_zero",{-0.0f,-0.0f}}, {"nan",{NAN,1.0f}}, {"infinity",{INFINITY,-INFINITY}}};
    for (const auto& test : special) {
        float cpu=tree_sum(test.second),gpu=gpu_sum(m,test.second,false);
        emit(@{@"type":@"exceptional_probe",@"name":str(test.first),@"cpu_bits":@(bits(cpu)),
               @"gpu_bits":@(bits(gpu)),@"bit_equal":@(bits(cpu)==bits(gpu)),@"required_conformance":@NO});
    }
    emit(@{@"type":@"numerical_summary",@"matching_routes":@(equal),@"order_tree_differences":@(different),@"passed":@YES});
}

struct CheckShape { uint32_t count, source_count, increment, unchecked; };
static uint32_t checked(Metal& m, const std::vector<uint32_t>& source, const std::vector<uint32_t>& indices,
                         uint32_t increment, bool unchecked, std::vector<uint32_t>& published) {
    auto in=m.buffer(source.size()*4), ix=m.buffer(indices.size()*4), out=m.buffer(indices.size()*4), error=m.buffer(4);
    if (!source.empty()) memcpy(in.contents,source.data(),source.size()*4);
    if (!indices.empty()) memcpy(ix.contents,indices.data(),indices.size()*4);
    std::fill_n((uint32_t*)out.contents,std::max(size_t(1),indices.size()),0xbadbad00u);
    *(uint32_t*)error.contents=UINT32_MAX;
    auto cb=[m.queue commandBuffer];
    if (!indices.empty()) {
        CheckShape shape{uint32_t(indices.size()),uint32_t(source.size()),increment,uint32_t(unchecked)};
        auto e=[cb computeCommandEncoder];
        [e setComputePipelineState:m.pipelines[@"checked_map"]];
        [e setBuffer:in offset:0 atIndex:0]; [e setBuffer:out offset:0 atIndex:1];
        [e setBuffer:ix offset:0 atIndex:2]; [e setBuffer:error offset:0 atIndex:3];
        [e setBytes:&shape length:sizeof(shape) atIndex:4];
        [e dispatchThreadgroups:MTLSizeMake((shape.count+255)/256,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];
        [e endEncoding];
    }
    m.finish(cb);
    uint32_t failure=*(uint32_t*)error.contents;
    published.clear();
    if (failure==UINT32_MAX) published.assign((uint32_t*)out.contents,(uint32_t*)out.contents+indices.size());
    return failure;
}

static void failures(Metal& m) {
    unsigned cases=0;
    std::mt19937 rng(60013);
    for (uint32_t count : {0,1,3,255,256,257,1003}) {
        for (uint32_t kind=0;kind<4;++kind) {
            std::vector<uint32_t> input(100),indices(count),expected,published;
            for (auto& v : input) v=rng()%100000;
            for (auto& v : indices) v=rng()%input.size();
            if (count && kind==1) indices[count/2]=100;
            if (count && kind==2) { indices[count/2]=5; input[5]=UINT32_MAX; }
            if (count && kind==3) { indices[0]=UINT32_MAX; indices[count-1]=100; }
            uint32_t expected_error=UINT32_MAX;
            for (size_t i=0;i<indices.size();++i) {
                if (indices[i]>=input.size() || uint64_t(input[indices[i]])+17>UINT32_MAX) {
                    expected_error=uint32_t(i); break;
                }
                expected.push_back(input[indices[i]]+17);
            }
            if (expected_error!=UINT32_MAX) expected.clear();
            uint32_t got=checked(m,input,indices,17,false,published);
            require(got==expected_error && published==expected,"Checked-map failure contract mismatch"); ++cases;
            emit(@{@"type":@"checked_case",@"count":@(count),@"kind":@(kind),@"expected_failure":@(expected_error),
                   @"actual_failure":@(got),@"published_count":@(published.size())});
        }
    }
    std::vector<uint32_t> published;
    uint32_t mutant=checked(m,{UINT32_MAX},{0},1,true,published);
    bool detected=mutant==UINT32_MAX && published==std::vector<uint32_t>{0};
    require(detected,"Unchecked-overflow control did not expose the semantic defect");
    emit(@{@"type":@"failure_summary",@"cases":@(cases),@"unchecked_overflow_detected":@(detected),@"passed":@YES});
}

// @ref LLP 0001.013#23-make-placement-layout-and-lifetime-visible — logical close must not release the submission lease
struct Lease {
    uint32_t generation=1;
    bool closed=false, pending=false;
    id<MTLBuffer> application, operation;
    bool accepts(uint32_t g) const { return !closed && g==generation; }
    void close() { closed=true; application=nil; }
    bool invariant() const { return !pending || operation!=nil; }
};

static void lifetime(Metal& m) {
    Lease lease;
    lease.application=m.buffer(16); lease.operation=lease.application; lease.pending=true;
    auto out=m.buffer(4);
    uint32_t input[]={0xff123456,0xffabcdef,0x80665544,0x00776655},expected=0;
    memcpy(lease.application.contents,input,16); reference(input,&expected,1,1);
    auto event=[m.device newSharedEvent]; require(event!=nil,"Shared events unsupported");
    auto cb=[m.queue commandBuffer];
    [cb encodeWaitForEvent:event value:1];
    m.encode(cb,@"fused",lease.application,out,Shape{1,1});
    [cb commit];
    lease.close();
    bool pending_ok=lease.invariant() && !lease.accepts(1) && event.signaledValue==0;
    Lease wrong; wrong.pending=true; wrong.operation=nil;
    bool mutant_detected=!wrong.invariant();
    event.signaledValue=1;
    [cb waitUntilCompleted];
    require(pending_ok && mutant_detected,"Pending-close ownership invariant failed");
    require(cb.status==MTLCommandBufferStatusCompleted && *(uint32_t*)out.contents==expected,"Retained operation failed");
    bool driver_retained=cb.retainedReferences;
    lease.pending=false; lease.operation=nil;
    bool released=lease.operation==nil;
    lease.generation++; lease.closed=false; lease.application=m.buffer(16);
    require(!lease.accepts(1) && lease.accepts(2),"Stale generation accepted");
    emit(@{@"type":@"lifetime",@"pending_close_retained":@(pending_ok),@"operation_lease_released_after_completion":@(released),
           @"stale_generation_rejected":@YES,@"premature_release_model_detected":@(mutant_detected),
           @"metal_retained_references":@(driver_retained),@"device_loss_tested":@NO,@"passed":@YES});
}

static void measure(Metal& m, int rounds) {
    const std::vector<std::pair<uint32_t,uint32_t>> sizes={{16,16},{64,64},{320,180},{640,360},{960,540},{1920,1080}};
    std::mt19937 rng(130013);
    for (auto [w,h] : sizes) {
        @autoreleasepool {
            Image im(m,w,h);
            uint32_t state=0x1234abcd;
            for (size_t i=0;i<size_t(im.n)*4;++i) {
                state^=state<<13; state^=state>>17; state^=state<<5;
                ((uint32_t*)im.input.contents)[i]=state;
            }
            im.prepare(m);
            auto order=arms();
            for (int round=-5;round<rounds;++round) {
                std::shuffle(order.begin(),order.end(),rng);
                for (const auto& arm : order) {
                    @autoreleasepool {
                        Sample s=run_arm(m,im,arm);
                        require(validate(m,im,arm),"Measured output mismatch");
                        if (round>=0) emit(@{@"type":@"sample",@"arm":str(arm),@"width":@(w),@"height":@(h),
                                             @"round":@(round),@"wall_ns":@(s.wall_ns),@"gpu_ns":@(s.gpu_ns),
                                             @"blit_bytes":@(s.bytes),@"launches":@(s.launches),@"submissions":@(s.submissions),
                                             @"thermal_state":@([NSProcessInfo processInfo].thermalState),@"validated":@YES});
                    }
                }
            }
        }
    }
}

int main(int argc,char** argv) {
    @autoreleasepool {
        try {
            require(argc==4,"Usage: gpu-compute kernels.metal fixtures.json rounds");
            int rounds=std::stoi(argv[3]); require(rounds>=0 && rounds<=100,"Rounds out of range");
            Metal m([NSString stringWithUTF8String:argv[1]]);
            fixtures(m,[NSString stringWithUTF8String:argv[2]]);
            numerical(m); failures(m); lifetime(m);
            if (rounds) measure(m,rounds);
            emit(@{@"type":@"complete",@"passed":@YES,@"rounds":@(rounds)});
            return 0;
        } catch (const std::exception& e) {
            emit(@{@"type":@"fatal",@"message":[NSString stringWithUTF8String:e.what()]});
            return 1;
        }
    }
}
