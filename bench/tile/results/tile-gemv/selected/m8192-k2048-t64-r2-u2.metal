#include <metal_stdlib>
#include <metal_simdgroup_matrix>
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

// execution contract: SIMD width 32; dispatch exactly the threads and grid below.
// threads_per_threadgroup = 64
// grid = [2048, 1]
kernel void tile_q4_matvec(
  device const uchar* d_W [[buffer(0)]],
  device const float* d_X [[buffer(1)]],
  device float* d_Y [[buffer(2)]],
  uint3 tile_gid [[threadgroup_position_in_grid]],
  uint tile_tid [[thread_index_in_threadgroup]],
  uint tile_simd [[simdgroup_index_in_threadgroup]],
  uint tile_lane [[thread_index_in_simdgroup]]) {
  for (long g_round = 0L; g_round < 1L; g_round += 1L) {
    long g_local = (((g_round * 2L) + long(tile_simd)) * 2L);
    long g_base = ((long(tile_gid.x) * 4L) + g_local);
    float4 g_a0 = float4(as_type<float>(0x00000000u));
    float4 g_a1 = float4(as_type<float>(0x00000000u));
    for (long g_k = 0L; g_k < 4L; g_k += 1L) {
      long g_b0 = ((g_k * 16L) + ((long(tile_lane) / 4L) + 0L));
      float4 g_x0_0 = float4(*reinterpret_cast<device const float4*>(&d_X[long(uint(((g_b0 * 32L) + (((long(tile_lane) % 4L) * 4L) + 0L))))]));
      float4 g_x0_1 = float4(*reinterpret_cast<device const float4*>(&d_X[long(uint(((g_b0 * 32L) + (((long(tile_lane) % 4L) * 4L) + 16L))))]));
      float g_d0_0 = float(*reinterpret_cast<device const half*>(&d_W[long(uint(((((g_base + 0L) * 64L) + g_b0) * 18L)))]));
      uchar4 g_q0_0 = uchar4(*reinterpret_cast<device const packed_uchar4*>(&d_W[long(uint((((((g_base + 0L) * 64L) + g_b0) * 18L) + (2L + ((long(tile_lane) % 4L) * 4L)))))]));
      g_a0 = fma((float4(int4((g_q0_0 & uchar4(15))) - int4(8)) * g_d0_0), g_x0_0, g_a0);
      g_a0 = fma((float4(int4((g_q0_0 >> uchar4(4))) - int4(8)) * g_d0_0), g_x0_1, g_a0);
      float g_d0_1 = float(*reinterpret_cast<device const half*>(&d_W[long(uint(((((g_base + 1L) * 64L) + g_b0) * 18L)))]));
      uchar4 g_q0_1 = uchar4(*reinterpret_cast<device const packed_uchar4*>(&d_W[long(uint((((((g_base + 1L) * 64L) + g_b0) * 18L) + (2L + ((long(tile_lane) % 4L) * 4L)))))]));
      g_a1 = fma((float4(int4((g_q0_1 & uchar4(15))) - int4(8)) * g_d0_1), g_x0_0, g_a1);
      g_a1 = fma((float4(int4((g_q0_1 >> uchar4(4))) - int4(8)) * g_d0_1), g_x0_1, g_a1);
      long g_b1 = ((g_k * 16L) + ((long(tile_lane) / 4L) + 8L));
      float4 g_x1_0 = float4(*reinterpret_cast<device const float4*>(&d_X[long(uint(((g_b1 * 32L) + (((long(tile_lane) % 4L) * 4L) + 0L))))]));
      float4 g_x1_1 = float4(*reinterpret_cast<device const float4*>(&d_X[long(uint(((g_b1 * 32L) + (((long(tile_lane) % 4L) * 4L) + 16L))))]));
      float g_d1_0 = float(*reinterpret_cast<device const half*>(&d_W[long(uint(((((g_base + 0L) * 64L) + g_b1) * 18L)))]));
      uchar4 g_q1_0 = uchar4(*reinterpret_cast<device const packed_uchar4*>(&d_W[long(uint((((((g_base + 0L) * 64L) + g_b1) * 18L) + (2L + ((long(tile_lane) % 4L) * 4L)))))]));
      g_a0 = fma((float4(int4((g_q1_0 & uchar4(15))) - int4(8)) * g_d1_0), g_x1_0, g_a0);
      g_a0 = fma((float4(int4((g_q1_0 >> uchar4(4))) - int4(8)) * g_d1_0), g_x1_1, g_a0);
      float g_d1_1 = float(*reinterpret_cast<device const half*>(&d_W[long(uint(((((g_base + 1L) * 64L) + g_b1) * 18L)))]));
      uchar4 g_q1_1 = uchar4(*reinterpret_cast<device const packed_uchar4*>(&d_W[long(uint((((((g_base + 1L) * 64L) + g_b1) * 18L) + (2L + ((long(tile_lane) % 4L) * 4L)))))]));
      g_a1 = fma((float4(int4((g_q1_1 & uchar4(15))) - int4(8)) * g_d1_1), g_x1_0, g_a1);
      g_a1 = fma((float4(int4((g_q1_1 >> uchar4(4))) - int4(8)) * g_d1_1), g_x1_1, g_a1);
    }
    float g_h0 = ((g_a0.x + g_a0.y) + (g_a0.z + g_a0.w));
    float g_s0 = simd_sum(g_h0);
    if ((((long(tile_lane) < 1L) && ((g_base + 0L) < 8192L)) && ((g_local + 0L) < 4L))) {
      d_Y[(g_base + 0L)] = g_s0;
    }
    float g_h1 = ((g_a1.x + g_a1.y) + (g_a1.z + g_a1.w));
    float g_s1 = simd_sum(g_h1);
    if ((((long(tile_lane) < 1L) && ((g_base + 1L) < 8192L)) && ((g_local + 1L) < 4L))) {
      d_Y[(g_base + 1L)] = g_s1;
    }
  }
}
