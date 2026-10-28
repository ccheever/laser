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
// threads_per_threadgroup = 128
// grid = [16, 64]
kernel void prefill_down(
  device const uchar* down [[buffer(0)]],
  device const ushort* ffh [[buffer(1)]],
  device float* down_raw [[buffer(2)]],
  uint3 tile_gid [[threadgroup_position_in_grid]],
  uint tile_tid [[thread_index_in_threadgroup]],
  uint tile_simd [[simdgroup_index_in_threadgroup]],
  uint tile_lane [[thread_index_in_simdgroup]]) {
  threadgroup ushort pa[2048];
  threadgroup ushort pb[2048];
  { tensor<threadgroup half,dextents<int,2>,tensor_inline> tile_pf_a((threadgroup half*)pa,dextents<int,2>(64,32)); tensor<threadgroup half,dextents<int,2>,tensor_inline> tile_pf_b((threadgroup half*)pb,dextents<int,2>(32,64)); tensor<device float,dextents<int,2>,tensor_inline> tile_pf_c_base(down_raw,dextents<int,2>(2048,512));auto tile_pf_c=tile_pf_c_base.slice(int((long(tile_gid.y) * 32L)),int((long(tile_gid.x) * 32L))); constexpr auto tile_pf_desc=mpp::tensor_ops::matmul2d_descriptor(32,32,64,false,false,false,mpp::tensor_ops::matmul2d_descriptor::mode::multiply_accumulate);mpp::tensor_ops::matmul2d<tile_pf_desc,execution_simdgroups<4>> tile_pf_op;auto tile_pf_acc=tile_pf_op.get_destination_cooperative_tensor<decltype(tile_pf_a),decltype(tile_pf_b),float>();for(ushort tile_pf_i=0;tile_pf_i<tile_pf_acc.get_capacity();tile_pf_i++)tile_pf_acc[tile_pf_i]=0.0f; for(uint tile_pf_kt=0;tile_pf_kt<8192;tile_pf_kt+=64) {
for(uint tile_pf_i=tile_tid;tile_pf_i<2048;tile_pf_i+=128) pa[tile_pf_i]=ffh[(((long(tile_gid.x) * 32L))+tile_pf_i/64)*8192+tile_pf_kt+tile_pf_i%64];
for(uint tile_pf_i=tile_tid;tile_pf_i<2048;tile_pf_i+=128) {uint tile_pf_r=tile_pf_i/64,tile_pf_j=tile_pf_i%64;long tile_pf_off=(((long(tile_gid.y) * 32L) * 4608L))+tile_pf_r*4608+(tile_pf_kt+tile_pf_j)/32*18;ushort tile_pf_d=ushort(down[tile_pf_off])|(ushort(down[tile_pf_off+1])<<8);uint tile_pf_q=down[tile_pf_off+2+tile_pf_j%16];float tile_pf_w=float(as_type<half>(tile_pf_d))*float(int(tile_pf_j%32<16?tile_pf_q&15:tile_pf_q>>4)-8);pb[tile_pf_j*32+tile_pf_r]=as_type<ushort>(half(tile_pf_w));} threadgroup_barrier(mem_flags::mem_threadgroup);tile_pf_op.run(tile_pf_a,tile_pf_b,tile_pf_acc);threadgroup_barrier(mem_flags::mem_threadgroup);} tile_pf_acc.store(tile_pf_c);}
}
