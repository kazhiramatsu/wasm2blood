// The SIMD workloads. `prepare` fills the input, and each of the others does some 10 ms of work. The same source makes the native
// program.
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "meshoptimizer/meshoptimizer.h"

#ifdef __wasm__
#include <wasm_simd128.h>
#define EXPORT(NAME) __attribute__((export_name(#NAME)))
#else
#define EXPORT(NAME)
#endif

typedef uint8_t u8x16 __attribute__((vector_size(16)));
typedef uint32_t u32x4 __attribute__((vector_size(16)));
typedef int64_t i64x2 __attribute__((vector_size(16)));
typedef double f64x2 __attribute__((vector_size(16)));

enum { SIDE = 256, BYTES = 1 << 18, VERTICES = 16384 };

static _Alignas(16) uint8_t bytes[BYTES], more[BYTES], out[BYTES + 64];
static _Alignas(16) float left[SIDE][SIDE], right[SIDE][SIDE];

struct vertex {
  int16_t position[4];
  int8_t normal[4];
  uint16_t uv[2];
};
static struct vertex vertices[VERTICES];
static unsigned char packed[VERTICES * sizeof(struct vertex) * 5 / 4 + 1024];
static size_t packed_size;

EXPORT(prepare) void prepare(void) {
  uint32_t s = 0x9e3779b9;
  for (int i = 0; i < BYTES; ++i) {
    s ^= s << 13, s ^= s >> 17, s ^= s << 5;
    // Text with a line break about every 50 characters, and pixels.
    bytes[i] = s % 50 ? 'A' + s / 64 % 58 : '\n';
    more[i] = s >> 24;
  }
  for (int i = 0; i < SIDE; ++i)
    for (int k = 0; k < SIDE; ++k) {
      left[i][k] = (float)(int8_t)more[i * SIDE + k] / 16.0f;
      right[i][k] = (float)(int8_t)bytes[i * SIDE + k] / 32.0f;
    }
  // A surface whose vertices lie next to each other, as in a real mesh.
  for (int i = 0; i < VERTICES; ++i) {
    int x = i % 128, y = i / 128;
    struct vertex v = {{x * 200, y * 200, (int16_t)((x - 64) * (y - 64) + more[i] % 8), 0}, {x - 64, y - 64, 100, 0}, {x * 512, y * 512}};
    vertices[i] = v;
  }
  packed_size = meshopt_encodeVertexBuffer(packed, sizeof packed, vertices, VERTICES, sizeof(struct vertex));
}

// What the others leave: 256 KB.
EXPORT(output) void *output(void) { return out; }

// Matrices of `float`, vectorized by the compiler.
EXPORT(matmul) void matmul(void) {
  float (*to)[SIDE] = (float (*)[SIDE])out;
  for (int round = 0; round < 3; ++round) {
    memset(out, 0, SIDE * SIDE * sizeof(float));
    for (int i = 0; i < SIDE; ++i)
      for (int k = 0; k < SIDE; ++k) {
        float f = left[i][k] + (float)round;
        for (int j = 0; j < SIDE; ++j) to[i][j] += f * right[k][j];
      }
  }
}

// What a neural network with weights of 8 bits does most of the time.
static int32_t dot(const int8_t *a, const int8_t *b) {
#ifdef __wasm_simd128__
  v128_t sum = wasm_i32x4_splat(0);
  for (int i = 0; i < 1024; i += 16) {
    v128_t v = wasm_v128_load(a + i), w = wasm_v128_load(b + i);
    sum = wasm_i32x4_add(sum, wasm_i32x4_dot_i16x8(wasm_i16x8_extend_low_i8x16(v), wasm_i16x8_extend_low_i8x16(w)));
    sum = wasm_i32x4_add(sum, wasm_i32x4_dot_i16x8(wasm_i16x8_extend_high_i8x16(v), wasm_i16x8_extend_high_i8x16(w)));
  }
  return wasm_i32x4_extract_lane(sum, 0) + wasm_i32x4_extract_lane(sum, 1) + wasm_i32x4_extract_lane(sum, 2) + wasm_i32x4_extract_lane(sum, 3);
#else
  int32_t sum = 0;
  for (int i = 0; i < 1024; ++i) sum += a[i] * b[i];
  return sum;
#endif
}
EXPORT(dot8) void dot8(void) {
  int32_t *to = (int32_t *)out;
  for (int n = 0; n < 16; ++n)
    for (int row = 0; row < 4096; ++row) to[n * 4096 + row] = dot((const int8_t *)more + row % 256 * 1024, (const int8_t *)bytes + (row / 256 + n) * 1024);
}

// Two points at a time, in `double`.
EXPORT(mandelbrot) void mandelbrot(void) {
  for (int y = 0; y < 200; ++y)
    for (int x = 0; x < 200; x += 2) {
      f64x2 cr = {x / 80.0 - 2.0, (x + 1) / 80.0 - 2.0}, ci = {y / 80.0 - 1.25, y / 80.0 - 1.25};
      f64x2 r = cr, i = ci;
      i64x2 count = {0, 0};
      for (int n = 0; n < 500; ++n) {
        f64x2 rr = r * r, ii = i * i;
        i64x2 inside = rr + ii <= 4.0;
        if (!(inside[0] | inside[1])) break;
        count -= inside;
        i = 2.0 * r * i + ci;
        r = rr - ii + cr;
      }
      out[y * 200 + x] = count[0];
      out[y * 200 + x + 1] = count[1];
    }
}

// ChaCha20, four blocks at a time.
#define TURN(V, N) ((V) << (N) | (V) >> (32 - (N)))
#define QUARTER(A, B, C, D) \
  A += B, D = TURN(D ^ A, 16), C += D, B = TURN(B ^ C, 12), A += B, D = TURN(D ^ A, 8), C += D, B = TURN(B ^ C, 7)
EXPORT(chacha20) void chacha20(void) {
  static const uint32_t start[16] = {0x61707865, 0x3320646e, 0x79622d32, 0x6b206574, 1, 2, 3, 4, 5, 6, 7, 8, 0, 9, 10, 11};
  for (int round = 0; round < 32; ++round)
    for (int at = 0; at < BYTES; at += 256) {
      u32x4 s[16], v[16];
      for (int i = 0; i < 16; ++i) s[i] = v[i] = (u32x4){} + start[i];
      s[12] += (u32x4){0, 1, 2, 3} + (uint32_t)(round * BYTES + at) / 64;
      v[12] = s[12];
      for (int i = 0; i < 10; ++i) {
        QUARTER(v[0], v[4], v[8], v[12]);
        QUARTER(v[1], v[5], v[9], v[13]);
        QUARTER(v[2], v[6], v[10], v[14]);
        QUARTER(v[3], v[7], v[11], v[15]);
        QUARTER(v[0], v[5], v[10], v[15]);
        QUARTER(v[1], v[6], v[11], v[12]);
        QUARTER(v[2], v[7], v[8], v[13]);
        QUARTER(v[3], v[4], v[9], v[14]);
      }
      for (int i = 0; i < 16; i += 4) {
        u32x4 a = v[i] + s[i], b = v[i + 1] + s[i + 1], c = v[i + 2] + s[i + 2], d = v[i + 3] + s[i + 3];
        u32x4 ab = __builtin_shufflevector(a, b, 0, 4, 1, 5), cd = __builtin_shufflevector(c, d, 0, 4, 1, 5);
        u32x4 ef = __builtin_shufflevector(a, b, 2, 6, 3, 7), gh = __builtin_shufflevector(c, d, 2, 6, 3, 7);
        u32x4 blocks[4] = {__builtin_shufflevector(ab, cd, 0, 1, 4, 5), __builtin_shufflevector(ab, cd, 2, 3, 6, 7),
                           __builtin_shufflevector(ef, gh, 0, 1, 4, 5), __builtin_shufflevector(ef, gh, 2, 3, 6, 7)};
        for (int k = 0; k < 4; ++k) *(u32x4 *)(out + at + k * 64 + i * 4) = blocks[k] ^ *(u32x4 *)(bytes + at + k * 64 + i * 4);
      }
    }
}

// Where the lines of a text begin, 16 bytes at a time, and all of it in lower case.
#ifdef __wasm_simd128__
static inline uint32_t mask(u8x16 v) { return wasm_i8x16_bitmask((v128_t)v); }
#elif defined(__aarch64__)
#include <arm_neon.h>
static inline uint32_t mask(u8x16 v) {
  static const uint8x16_t bit = {1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128};
  uint8x16_t b = vandq_u8((uint8x16_t)v, bit);
  return vaddv_u8(vget_low_u8(b)) | (uint32_t)vaddv_u8(vget_high_u8(b)) << 8;
}
#else
#include <emmintrin.h>
static inline uint32_t mask(u8x16 v) { return _mm_movemask_epi8((__m128i)v); }
#endif
EXPORT(lines) void lines(void) {
  uint32_t *starts = (uint32_t *)(out + BYTES / 2);
  for (int round = 0; round < 500; ++round) {
    int count = 0;
    for (int at = 0; at < BYTES / 2; at += 16) {
      u8x16 v = *(const u8x16 *)(bytes + at);
      for (uint32_t found = mask((u8x16)(v == '\n')); found; found &= found - 1) starts[count++] = at + __builtin_ctz(found) + 1;
      u8x16 capital = (u8x16)(v >= 'A') & (u8x16)(v <= 'Z');
      *(u8x16 *)(out + at) = v + (capital & 32);
    }
    starts[count] = count;
  }
}

// Pixels over others, half transparent in different degrees, vectorized by the compiler.
EXPORT(blend) void blend(void) {
  for (int round = 0; round < 200; ++round) {
    int alpha = 20 + round;
    for (int i = 0; i < BYTES; ++i) {
      int mixed = bytes[i] * alpha + more[i] * (255 - alpha) + 128;
      out[i] = (mixed + (mixed >> 8)) >> 8;
    }
  }
}

// Unpacks the vertices of a mesh with meshoptimizer.
EXPORT(mesh) void mesh(void) {
  for (int round = 0; round < 150; ++round)
    if (meshopt_decodeVertexBuffer(out, VERTICES, sizeof(struct vertex), packed, packed_size) != 0) out[0] ^= 1;
}

#ifndef __wasm__
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
int main(int count, char **words) {
  static const struct { const char *name; void (*run)(void); } all[] = {
      {"matmul", matmul}, {"dot8", dot8}, {"mandelbrot", mandelbrot}, {"chacha20", chacha20}, {"lines", lines}, {"blend", blend}, {"mesh", mesh}};
  if (count != 3) return 2;
  prepare();
  for (size_t i = 0; i < sizeof all / sizeof all[0]; ++i) {
    if (strcmp(words[1], all[i].name)) continue;
    double best = 1e300;
    for (int n = atoi(words[2]); n > 0; --n) {
      struct timespec a, b;
      clock_gettime(CLOCK_MONOTONIC, &a);
      all[i].run();
      clock_gettime(CLOCK_MONOTONIC, &b);
      double took = (b.tv_sec - a.tv_sec) * 1e9 + (b.tv_nsec - a.tv_nsec);
      if (took < best) best = took;
    }
    uint64_t h = 14695981039346656037u;
    for (int k = 0; k < BYTES; ++k) h = (h ^ out[k]) * 1099511628211u;
    printf("%.0f %llu 0\n", best, (unsigned long long)h);
    return 0;
  }
  return 2;
}
#endif
