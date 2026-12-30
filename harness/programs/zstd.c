// The zstd workload on the original C library. `compress` makes its input.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <zstd.h>

enum { SIZE = 32 << 20 };

static double now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return t.tv_sec * 1e9 + t.tv_nsec;
}

static size_t load(const char *path, char *to) {
  FILE *f = fopen(path, "rb");
  size_t size = f ? fread(to, 1, SIZE, f) : 0;
  if (!size) exit(1);
  fclose(f);
  return size;
}

int main(int argc, char **argv) {
  char *in = malloc(SIZE), *out = malloc(SIZE);
  if (argc == 4 && !strcmp(argv[1], "compress")) {
    size_t size = ZSTD_compress(out, SIZE, in, load(argv[2], in), 3);
    FILE *f = fopen(argv[3], "wb");
    return !f || ZSTD_isError(size) || fwrite(out, 1, size, f) != size || fclose(f);
  }
  size_t size = load("data/text.zst", in), full = 0;
  double best = 1e300;
  for (int reps = atoi(argv[2]); reps > 0; reps--) {
    double start = now();
    full = ZSTD_decompress(out, SIZE, in, size);
    double took = now() - start;
    if (took < best) best = took;
  }
  if (ZSTD_isError(full)) return 1;
  uint64_t h = 14695981039346656037u;
  for (size_t i = 0; i < full; i++) h = (h ^ (uint8_t)out[i]) * 1099511628211u;
  printf("%.0f %llu 0\n", best, (unsigned long long)h);
}
