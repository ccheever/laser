#include <metal_stdlib>
using namespace metal;

// @ref LLP 0001.013#23-make-placement-layout-and-lifetime-visible — compare identical stages with different execution plans
uint4 unpack(uint p) { return uint4(p&255, (p>>8)&255, (p>>16)&255, p>>24); }
uint pack(uint4 p) { return p.x | (p.y<<8) | (p.z<<16) | (p.w<<24); }
uint resized(device const uint* input, uint gid, uint width) {
    uint y = gid/width, x = gid%width, i = 4*y*width+2*x;
    return pack((unpack(input[i])+unpack(input[i+1])+
                 unpack(input[i+2*width])+unpack(input[i+2*width+1])+2)/4);
}
uint colored(uint p) {
    uint4 v = unpack(p);
    return pack(min(uint4(255), (v*uint4(282,256,230,256)+uint4(768,1280,1792,0))/256));
}
uint composited(uint p) {
    uint4 v = unpack(p);
    uint3 rgb = (v.xyz*v.w+uint3(17,43,91)*(255-v.w)+127)/255;
    return pack(uint4(rgb,255));
}
struct Shape { uint width; uint count; };
kernel void resize_stage(device const uint* in [[buffer(0)]], device uint* out [[buffer(1)]],
                         constant Shape& s [[buffer(2)]], uint i [[thread_position_in_grid]]) {
    if (i < s.count) out[i] = resized(in,i,s.width);
}
kernel void color_stage(device const uint* in [[buffer(0)]], device uint* out [[buffer(1)]],
                        constant Shape& s [[buffer(2)]], uint i [[thread_position_in_grid]]) {
    if (i < s.count) out[i] = colored(in[i]);
}
kernel void composite_stage(device const uint* in [[buffer(0)]], device uint* out [[buffer(1)]],
                            constant Shape& s [[buffer(2)]], uint i [[thread_position_in_grid]]) {
    if (i < s.count) out[i] = composited(in[i]);
}
kernel void fused(device const uint* in [[buffer(0)]], device uint* out [[buffer(1)]],
                  constant Shape& s [[buffer(2)]], uint i [[thread_position_in_grid]]) {
    if (i < s.count) out[i] = composited(colored(resized(in,i,s.width)));
}
kernel void fused_wrong(device const uint* in [[buffer(0)]], device uint* out [[buffer(1)]],
                        constant Shape& s [[buffer(2)]], uint i [[thread_position_in_grid]]) {
    if (i >= s.count) return;
    uint4 v = unpack(resized(in,i,s.width));
    uint wrong = pack(min(uint4(255), (v*uint4(283,256,230,256)+uint4(768,1280,1792,0))/256));
    out[i] = composited(wrong);
}

// @ref LLP 0001.013#24-keep-numerical-contracts-explicit — masked lanes still participate in every barrier
kernel void reduce_tree(device const float* in [[buffer(0)]], device float* out [[buffer(1)]],
                        constant uint& n [[buffer(2)]], uint i [[thread_position_in_grid]],
                        uint local [[thread_index_in_threadgroup]], uint group [[threadgroup_position_in_grid]]) {
    threadgroup float scratch[256];
    scratch[local] = i < n ? in[i] : 0.0f;
    threadgroup_barrier(mem_flags::mem_threadgroup);
    for (uint stride = 128; stride > 0; stride /= 2) {
        if (local < stride) scratch[local] = scratch[local] + scratch[local+stride];
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
    if (local == 0) out[group] = scratch[0];
}
kernel void reduce_ordered(device const float* in [[buffer(0)]], device float* out [[buffer(1)]],
                           constant uint& n [[buffer(2)]], uint i [[thread_position_in_grid]]) {
    if (i != 0) return;
    float sum = 0.0f;
    for (uint k = 0; k < n; ++k) sum = sum + in[k];
    out[0] = sum;
}

// @ref LLP 0001.013#25-define-failures-at-the-computation-boundary — guarded access, stable error identity, withheld output
struct CheckShape { uint count; uint source_count; uint increment; uint unchecked; };
kernel void checked_map(device const uint* input [[buffer(0)]], device uint* output [[buffer(1)]],
                        device const uint* indices [[buffer(2)]], device atomic_uint* failure [[buffer(3)]],
                        constant CheckShape& s [[buffer(4)]], uint i [[thread_position_in_grid]]) {
    if (i >= s.count) return;
    uint index = indices[i];
    if (index >= s.source_count) {
        atomic_fetch_min_explicit(failure,i,memory_order_relaxed);
        return;
    }
    uint value = input[index];
    if (!s.unchecked && value > 0xffffffffu-s.increment) {
        atomic_fetch_min_explicit(failure,i,memory_order_relaxed);
        return;
    }
    output[i] = value+s.increment;
}
