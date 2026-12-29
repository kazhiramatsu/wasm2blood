// The workloads of bench.go in plain C, without WebAssembly in between: how fast the same source can get.
// One program for each hash (HASH, INIT and FINAL come from the command line) and one for JSON.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

static double best = 1e300;

static double now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return t.tv_sec * 1e9 + t.tv_nsec;
}

static void keep(double start) {
  double took = now() - start;
  if (took < best) best = took;
}

static uint64_t fnv(const uint8_t *bytes, size_t size) {
  uint64_t h = 14695981039346656037u;
  for (size_t i = 0; i < size; i++) h = (h ^ bytes[i]) * 1099511628211u;
  return h;
}

#ifdef HASH
#define WITH_BUFFER
#include HASH

static uint64_t run(const char *name, int reps) {
  while (reps--) {
    for (int i = 0; i < 16384; i++) main_buffer[i] = i * 7 + 3;
    double start = now();
    Hash_Init(INIT);
    for (int i = 0; i < 2048; i++) Hash_Update(16384);
    Hash_Final(FINAL);
    keep(start);
  }
  return fnv(main_buffer, SIZE);
}
#else
#include "cJSON.h"
#include <string.h>
void *buf(int);
cJSON *parse(const char *, int);
unsigned sum(cJSON *);
int print(cJSON *);
void del(cJSON *);

static uint64_t run(const char *name, int reps) {
  int all = !strcmp(name, "json"), times = all ? 1 : 20000;
  FILE *f = fopen(all ? "data/large.json" : "data/small.json", "rb");
  if (!f) exit(1);
  fseek(f, 0, SEEK_END);
  int size = ftell(f);
  rewind(f);
  char *src = buf(size);
  if (fread(src, 1, size, f) != size) exit(1);
  uint64_t h = 0;
  while (reps--) {
    double start = now();
    for (int i = 0; i < times; i++) {
      cJSON *r = parse(src, size);
      h = sum(r);
      if (all) h = h << 32 | (uint32_t)print(r);
      del(r);
    }
    keep(start);
  }
  return h;
}
#endif

int main(int argc, char **argv) {
  if (argc != 3) return 1;
  uint64_t h = run(argv[1], atoi(argv[2]));
  printf("%.0f %llu 0\n", best, (unsigned long long)h);
}
