// Process-local measurement hook; context ownership is explicit at the C boundary.
// Retain committed buffers, wait for completion, and read the same device timestamps
// as the native harness. Encoding and shader sources are unchanged.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <objc/runtime.h>
#include <mutex>
#include <vector>
#include <algorithm>

struct TimestampCapture {
    std::mutex lock;
    bool recording=false;
    std::vector<id<MTLCommandBuffer>> buffers;
    void (*original_commit)(id,SEL)=nullptr;
    Class metal_class=nullptr;
    IMP hook=nullptr;
};

extern "C" void* tc_install() {
    auto capture=new TimestampCapture;
    auto device=MTLCreateSystemDefaultDevice();auto queue=[device newCommandQueue];
    capture->metal_class=object_getClass([queue commandBuffer]);
    SEL sel=@selector(commit);
    Method method=class_getInstanceMethod(capture->metal_class,sel);
    capture->original_commit=(void(*)(id,SEL))method_getImplementation(method);
    capture->hook=imp_implementationWithBlock(^(id<MTLCommandBuffer> cb) {
        {std::lock_guard<std::mutex> guard(capture->lock);if(capture->recording)capture->buffers.push_back(cb);}
        capture->original_commit(cb,sel);
    });
    class_replaceMethod(capture->metal_class,sel,capture->hook,method_getTypeEncoding(method));
    return capture;
}
extern "C" const char* tc_class(void* context) {
    return class_getName(((TimestampCapture*)context)->metal_class);
}
extern "C" void tc_begin(void* context) {
    auto capture=(TimestampCapture*)context;
    std::lock_guard<std::mutex> guard(capture->lock);capture->buffers.clear();capture->recording=true;
}
extern "C" int tc_end(void* context,double* values) {
    auto capture=(TimestampCapture*)context;
    std::vector<id<MTLCommandBuffer>> copied;
    {std::lock_guard<std::mutex> guard(capture->lock);capture->recording=false;copied=capture->buffers;}
    double sum=0,first=1e100,last=0;int timed=0;
    for(auto cb:copied) {
        [cb waitUntilCompleted];
        if(cb.status!=MTLCommandBufferStatusCompleted || cb.GPUStartTime<=0 || cb.GPUEndTime<cb.GPUStartTime)return -1;
        // GGML commits an empty queue fence after compute; its duration is exactly zero.
        if(cb.GPUEndTime==cb.GPUStartTime)continue;
        timed++;sum+=cb.GPUEndTime-cb.GPUStartTime;
        first=std::min(first,cb.GPUStartTime);last=std::max(last,cb.GPUEndTime);
    }
    values[0]=sum;values[1]=timed==0?0:last-first;
    return timed;
}
extern "C" void tc_uninstall(void* context) {
    auto capture=(TimestampCapture*)context;
    Method method=class_getInstanceMethod(capture->metal_class,@selector(commit));
    class_replaceMethod(capture->metal_class,@selector(commit),(IMP)capture->original_commit,method_getTypeEncoding(method));
    imp_removeBlock(capture->hook);
    delete capture;
}
