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
// threads_per_threadgroup = 256
// grid = [32, 8]
kernel void tile_decode_attention_split(
  device const float* att_q [[buffer(0)]],
  device const ushort* att_k [[buffer(1)]],
  device const ushort* att_v [[buffer(2)]],
  device float* att_parts [[buffer(3)]],
  uint3 tile_gid [[threadgroup_position_in_grid]],
  uint tile_tid [[thread_index_in_threadgroup]],
  uint tile_simd [[simdgroup_index_in_threadgroup]],
  uint tile_lane [[thread_index_in_simdgroup]]) {
  threadgroup float att_local[528];
  tile_attention_state att_state;
  att_state.q0 = att_q[(long(tile_gid.x) * 64L) + tile_lane];
  att_state.q1 = att_q[(long(tile_gid.x) * 64L) + tile_lane + 32];
  att_state.m = -INFINITY; att_state.l = 0.0f; att_state.v0 = 0.0f; att_state.v1 = 0.0f;
  if ((long(tile_gid.y) < 8L)) {
    for (uint tile_att_token = 0; tile_att_token < 16; ++tile_att_token) {
      long tile_att_off = ((((long(tile_gid.x) / 4L) * 1024L) + ((long(tile_gid.y) * 128L) + (0L + long(tile_simd)))) * 64L) + tile_lane + tile_att_token * 512;
      float tile_att_score = simd_sum(fma(att_state.q0, float(as_type<half>(att_k[tile_att_off])), att_state.q1 * float(as_type<half>(att_k[tile_att_off+32])))) * 0.125f;
      float tile_att_m = max(att_state.m, tile_att_score);
      float tile_att_a = exp(att_state.m - tile_att_m), tile_att_b = exp(tile_att_score - tile_att_m);
      att_state.l = att_state.l * tile_att_a + tile_att_b;
      att_state.v0 = fma(tile_att_b, float(as_type<half>(att_v[tile_att_off])), att_state.v0 * tile_att_a);
      att_state.v1 = fma(tile_att_b, float(as_type<half>(att_v[tile_att_off+32])), att_state.v1 * tile_att_a);
      att_state.m = tile_att_m;
    }
  }
  {
    long tile_att_base = (long(tile_simd) * 66L);
    att_local[tile_att_base+tile_lane] = att_state.v0;
    att_local[tile_att_base+tile_lane+32] = att_state.v1;
    if (tile_lane == 0) { att_local[tile_att_base+64] = att_state.m; att_local[tile_att_base+65] = att_state.l; }
  }
  threadgroup_barrier(mem_flags::mem_threadgroup);
  {
    long tile_att_src = 0L, tile_att_dst = (((long(tile_gid.x) * 8L) + long(tile_gid.y)) * 66L);
    for (uint tile_att_dim = tile_tid; tile_att_dim < 64; tile_att_dim += 256) {
      float tile_att_m = -INFINITY;
      for (uint tile_att_s = 0; tile_att_s < 8; ++tile_att_s) tile_att_m = max(tile_att_m, att_local[tile_att_src+tile_att_s*66+64]);
      float tile_att_den = 0.0f, tile_att_val = 0.0f;
      for (uint tile_att_s = 0; tile_att_s < 8; ++tile_att_s) {
        long tile_att_b = tile_att_src+tile_att_s*66;
        float tile_att_a = att_local[tile_att_b+65] == 0.0f ? 0.0f : exp(att_local[tile_att_b+64]-tile_att_m);
        tile_att_den = fma(tile_att_a, att_local[tile_att_b+65], tile_att_den);
        tile_att_val = fma(tile_att_a, att_local[tile_att_b+tile_att_dim], tile_att_val);
      }
      att_parts[tile_att_dst+tile_att_dim] = tile_att_val;
      if (tile_att_dim == 0) { att_parts[tile_att_dst+64] = tile_att_m; att_parts[tile_att_dst+65] = tile_att_den; }
    }
  }
}
