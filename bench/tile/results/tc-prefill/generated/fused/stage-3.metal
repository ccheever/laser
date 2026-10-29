#include <metal_stdlib>
#include <metal_simdgroup_matrix>
#include <metal_tensor>
#include <MetalPerformancePrimitives/MetalPerformancePrimitives.h>
using namespace metal;
#pragma clang fp contract(off)
#pragma clang fp reassociate(off)
// Pure scalar support library. No memory accesses, barriers, or matrix calls.
inline float tile_canonical(float x) {
    return isnan(x) ? as_type<float>(0x7fc00000u) : x;
}
inline float tile_max_f32(float a, float b) {
    if (isnan(a) || isnan(b)) return as_type<float>(0x7fc00000u);
    if (a == 0.0f && b == 0.0f) return as_type<float>(as_type<uint>(a) & as_type<uint>(b));
    return a > b ? a : b;
}
inline float tile_add_f32(float a, float b) { return tile_canonical(a + b); }
inline float tile_sub_f32(float a, float b) { return tile_canonical(a - b); }
inline float tile_mul_f32(float a, float b) { return tile_canonical(a * b); }
inline float tile_div_f32(float a, float b) { return tile_canonical(a / b); }
inline float tile_f16_to_f32(ushort bits) {
    uint sign = (uint(bits) & 0x8000u) << 16;
    uint exponent = (bits >> 10) & 31;
    uint fraction = bits & 1023;
    uint word;
    if (exponent == 0 && fraction == 0) word = sign;
    else if (exponent == 0) {
        uint shift = clz(fraction) - 21;
        word = sign | ((113 - shift) << 23) | (((fraction << shift) & 1023) << 13);
    } else if (exponent == 31) word = sign | 0x7f800000u | (fraction << 13);
    else word = sign | ((exponent + 112) << 23) | (fraction << 13);
    return as_type<float>(word);
}
inline uint tile_round_shift(uint value, uint shift) {
    if (shift > 31) return 0;
    uint quotient = value >> shift;
    uint remainder = value & ((1u << shift) - 1);
    uint half_way = 1u << (shift - 1);
    return quotient + uint(remainder > half_way || (remainder == half_way && (quotient & 1) != 0));
}
inline ushort tile_f32_to_f16(float value) {
    uint bits = as_type<uint>(value);
    ushort sign = ushort((bits >> 16) & 0x8000u);
    int exponent = int((bits >> 23) & 255);
    uint fraction = bits & 0x7fffffu;
    if (exponent == 255) return sign | 0x7c00 | (fraction == 0 ? 0 : max(ushort(fraction >> 13), ushort(1)));
    if (exponent > 142) return sign | 0x7c00;
    if (exponent < 102) return sign;
    if (exponent < 113) return sign | ushort(tile_round_shift(fraction | 0x800000u, uint(126 - exponent)));
    return sign | ushort((uint(exponent - 112) << 10) + tile_round_shift(fraction, 13));
}
inline float tile_bf16_to_f32(ushort bits) { return as_type<float>(uint(bits) << 16); }
inline ushort tile_f32_to_bf16(float value) {
    uint bits = as_type<uint>(value);
    if ((bits & 0x7f800000u) == 0x7f800000u && (bits & 0x7fffffu) != 0)
        return ushort(bits >> 16) | ushort((bits & 0x7f0000u) == 0);
    return ushort((bits + 0x7fffu + ((bits >> 16) & 1)) >> 16);
}
inline int tile_float_to_i32(float value) {
    if (isnan(value)) return 0;
    if (value >= 2147483648.0f) return 2147483647;
    if (value <= -2147483648.0f) return (-2147483647 - 1);
    return int(value);
}
inline uchar tile_float_to_u8(float value) {
    if (isnan(value) || value <= 0.0f) return 0;
    if (value >= 255.0f) return 255;
    return uchar(value);
}
inline int tile_add_i32(int a, int b) { return as_type<int>(as_type<uint>(a) + as_type<uint>(b)); }
inline int tile_sub_i32(int a, int b) { return as_type<int>(as_type<uint>(a) - as_type<uint>(b)); }
inline int tile_mul_i32(int a, int b) { return as_type<int>(as_type<uint>(a) * as_type<uint>(b)); }
inline int tile_max_i32(int a, int b) { return max(a, b); }
inline uchar tile_add_u8(uchar a, uchar b) { return uchar(uint(a) + uint(b)); }
inline uchar tile_sub_u8(uchar a, uchar b) { return uchar(uint(a) - uint(b)); }
inline uchar tile_mul_u8(uchar a, uchar b) { return uchar(uint(a) * uint(b)); }
inline uchar tile_max_u8(uchar a, uchar b) { return max(a, b); }

struct tile_attention_state { float q0, q1, m, l, v0, v1; };

// execution contract: SIMD width 32; dispatch exactly the threads and grid below.
// threads_per_threadgroup = 32
// grid = [64, 32]
kernel void attend_prefill(
  device const float* q [[buffer(0)]],
  device const ushort* kc [[buffer(1)]],
  device const ushort* vc [[buffer(2)]],
  device float* attn [[buffer(3)]],
  uint3 tile_gid [[threadgroup_position_in_grid]],
  uint tile_tid [[thread_index_in_threadgroup]],
  uint tile_simd [[simdgroup_index_in_threadgroup]],
  uint tile_lane [[thread_index_in_simdgroup]]) {
  threadgroup ushort pfq[512];
  threadgroup ushort pfk[2048];
  threadgroup ushort pfp[256];
  threadgroup float pfs[256];
  threadgroup float pfo[512];
  threadgroup float pfml[24];
  {long tile_fa_q=((long(tile_gid.x) * 16384L) + (long(tile_gid.y) * 64L)),tile_fa_cache=((long(tile_gid.y) / 4L) * 32768L),tile_fa_out=((long(tile_gid.x) * 16384L) + (long(tile_gid.y) * 64L));uint tile_fa_first=(long(tile_gid.x) * 8L);
for(uint tile_fa_i=tile_tid;tile_fa_i<512;tile_fa_i+=32){pfq[tile_fa_i]=as_type<ushort>(half(q[tile_fa_q+(tile_fa_i/64)*2048+tile_fa_i%64]));pfo[tile_fa_i]=0.0f;}if(tile_tid<8){pfml[tile_tid]=-INFINITY;pfml[8+tile_tid]=0;}threadgroup_barrier(mem_flags::mem_threadgroup);
for(uint tile_fa_b=0;tile_fa_b<=tile_fa_first+7;tile_fa_b+=32){
for(uint tile_fa_i=tile_tid;tile_fa_i<2048;tile_fa_i+=32)pfk[tile_fa_i]=kc[tile_fa_cache+(tile_fa_b+tile_fa_i%32)*64+tile_fa_i/32];threadgroup_barrier(mem_flags::mem_threadgroup);
for(uint tile_fa_j=0;tile_fa_j<4;tile_fa_j++){simdgroup_float8x8 tile_fa_score=make_filled_simdgroup_matrix<float,8>(0.0f);for(uint tile_fa_d=0;tile_fa_d<8;tile_fa_d++){simdgroup_half8x8 tile_fa_qa,tile_fa_kb;simdgroup_load(tile_fa_qa,(threadgroup half*)pfq+tile_fa_d*8,64);simdgroup_load(tile_fa_kb,(threadgroup half*)pfk+tile_fa_d*8*32+tile_fa_j*8,32);simdgroup_multiply_accumulate(tile_fa_score,tile_fa_qa,tile_fa_kb,tile_fa_score);}simdgroup_store(tile_fa_score,pfs+tile_fa_j*8,32);}threadgroup_barrier(mem_flags::mem_threadgroup);
if(tile_tid<8){float tile_fa_max=-INFINITY;for(uint tile_fa_j=0;tile_fa_j<32;tile_fa_j++){float tile_fa_v=tile_fa_b+tile_fa_j<=tile_fa_first+tile_tid?pfs[tile_tid*32+tile_fa_j]*.125f:-INFINITY;pfs[tile_tid*32+tile_fa_j]=tile_fa_v;tile_fa_max=max(tile_fa_max,tile_fa_v);}float tile_fa_next=max(pfml[tile_tid],tile_fa_max);float tile_fa_alpha=exp(pfml[tile_tid]-tile_fa_next),tile_fa_sum=0;for(uint tile_fa_j=0;tile_fa_j<32;tile_fa_j++){float tile_fa_prob=exp(pfs[tile_tid*32+tile_fa_j]-tile_fa_next);tile_fa_sum+=tile_fa_prob;pfp[tile_tid*32+tile_fa_j]=as_type<ushort>(half(tile_fa_prob));}pfml[tile_tid]=tile_fa_next;pfml[8+tile_tid]=pfml[8+tile_tid]*tile_fa_alpha+tile_fa_sum;pfml[16+tile_tid]=tile_fa_alpha;}threadgroup_barrier(mem_flags::mem_threadgroup);
for(uint tile_fa_i=tile_tid;tile_fa_i<512;tile_fa_i+=32)pfo[tile_fa_i]*=pfml[16+tile_fa_i/64];threadgroup_barrier(mem_flags::mem_threadgroup);
for(uint tile_fa_d=0;tile_fa_d<8;tile_fa_d++){simdgroup_float8x8 tile_fa_acc;simdgroup_load(tile_fa_acc,pfo+tile_fa_d*8,64);for(uint tile_fa_j=0;tile_fa_j<4;tile_fa_j++){simdgroup_half8x8 tile_fa_pa,tile_fa_vb;simdgroup_load(tile_fa_pa,(threadgroup half*)pfp+tile_fa_j*8,32);simdgroup_load(tile_fa_vb,(device const half*)vc+tile_fa_cache+(tile_fa_b+tile_fa_j*8)*64+tile_fa_d*8,64);simdgroup_multiply_accumulate(tile_fa_acc,tile_fa_pa,tile_fa_vb,tile_fa_acc);}simdgroup_store(tile_fa_acc,pfo+tile_fa_d*8,64);}threadgroup_barrier(mem_flags::mem_threadgroup);}
for(uint tile_fa_i=tile_tid;tile_fa_i<512;tile_fa_i+=32)attn[tile_fa_out+(tile_fa_i/64)*2048+tile_fa_i%64]=pfo[tile_fa_i]/pfml[8+tile_fa_i/64];}
}
