// Two programs whose functions hand over to the next one with a tail call.
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifdef __wasm__
#define EXPORT(NAME) __attribute__((export_name(#NAME)))
#else
#define EXPORT(NAME)
#endif
#define TAIL __attribute__((musttail)) return

static uint8_t out[1 << 18] __attribute__((aligned(16)));
EXPORT(output) uint8_t *output(void) { return out; }

// ---- an interpreter with a function for each instruction, as CPython has it ----

enum {
  SET, MOVE, ADD_ONE, ADD, SUB, MUL, AND, OR, XOR, SHIFT_LEFT, SHIFT_RIGHT, LOAD, STORE, LESS, EQUAL, JUMP, JUMP_LESS, JUMP_NOT, JUMP_FEWER, STOP,
  OPERATIONS
};
// An instruction is a word: what to do, and up to three numbers of registers or a distance.
#define DO(op, a, b, c) ((uint32_t)(op) | (uint32_t)(a) << 8 | (uint32_t)(b) << 16 | (uint32_t)(uint8_t)(c) << 24)
#define A (word >> 8 & 255)
#define B (word >> 16 & 255)
#define C (word >> 24)
#define FAR ((int32_t)word >> 24)

typedef uint64_t Step(const uint32_t *at, uint64_t *r, uint8_t *memory, uint32_t word);
static Step *const steps[OPERATIONS];
#define STEP(name) static uint64_t name(const uint32_t *at, uint64_t *r, uint8_t *memory, uint32_t word)
#define NEXT do { word = *at; TAIL steps[word & 255](at + 1, r, memory, word); } while (0)

STEP(set) { r[A] = word >> 16; NEXT; }
STEP(move) { r[A] = r[B]; NEXT; }
STEP(add_one) { r[A] += 1; NEXT; }
STEP(add) { r[A] = r[B] + r[C]; NEXT; }
STEP(sub) { r[A] = r[B] - r[C]; NEXT; }
STEP(mul) { r[A] = r[B] * r[C]; NEXT; }
STEP(and) { r[A] = r[B] & r[C]; NEXT; }
STEP(or) { r[A] = r[B] | r[C]; NEXT; }
STEP(xor) { r[A] = r[B] ^ r[C]; NEXT; }
STEP(shift_left) { r[A] = r[B] << C; NEXT; }
STEP(shift_right) { r[A] = r[B] >> C; NEXT; }
STEP(load) { r[A] = memory[r[B]]; NEXT; }
STEP(store) { memory[r[A]] = (uint8_t)r[B]; NEXT; }
STEP(less) { r[A] = r[B] < r[C]; NEXT; }
STEP(equal) { r[A] = r[B] == r[C]; NEXT; }
STEP(jump) { at += (int32_t)word >> 8; NEXT; }
STEP(jump_less) { if (r[A] < r[B]) at += FAR; NEXT; }
STEP(jump_not) { if (r[A] == 0) at += FAR; NEXT; }
STEP(jump_fewer) { r[A] -= 1; if (r[A] != 0) at += FAR; NEXT; }
STEP(stop) { (void)at; (void)memory; return r[A]; }
static Step *const steps[OPERATIONS] = {
  set, move, add_one, add, sub, mul, and, or, xor, shift_left, shift_right, load, store, less, equal, jump, jump_less, jump_not, jump_fewer, stop
};

// Finds the prime numbers below the size, a few times, and makes a hash of them and of how far they are from each other.
enum { TIMES, SIZE, ONE, NONE, N, FLAG, OTHER, HASH, LAST, FAR_AWAY, REGISTERS };
static const uint32_t primes[] = {
  DO(SET, N, 0, 0),
  DO(STORE, N, ONE, 0),
  DO(ADD_ONE, N, 0, 0),
  DO(JUMP_LESS, N, SIZE, -3),
  DO(SET, N, 2, 0),
  DO(LOAD, FLAG, N, 0),
  DO(JUMP_NOT, FLAG, 0, 16),
  DO(SUB, FAR_AWAY, N, LAST),
  DO(MOVE, LAST, N, 0),
  DO(SHIFT_LEFT, OTHER, HASH, 7),
  DO(SHIFT_RIGHT, HASH, HASH, 57),
  DO(OR, HASH, HASH, OTHER),
  DO(XOR, HASH, HASH, N),
  DO(MUL, OTHER, FAR_AWAY, FAR_AWAY),
  DO(ADD, HASH, HASH, OTHER),
  DO(AND, FLAG, FAR_AWAY, ONE),
  DO(LESS, OTHER, FAR_AWAY, FLAG),
  DO(JUMP_NOT, OTHER, 0, 1),
  DO(JUMP, 4, 0, 0),
  DO(ADD, OTHER, N, N),
  DO(STORE, OTHER, NONE, 0),
  DO(ADD, OTHER, OTHER, N),
  DO(JUMP_LESS, OTHER, SIZE, -3),
  DO(ADD_ONE, N, 0, 0),
  DO(JUMP_LESS, N, SIZE, -20),
  DO(JUMP_FEWER, TIMES, 0, -26),
  DO(STOP, HASH, 0, 0),
};

EXPORT(interpreter) void interpreter(void) {
  uint64_t r[256] = {0};
  r[TIMES] = 10;
  r[SIZE] = 1 << 16;
  r[ONE] = 1;
  uint64_t hash = steps[primes[0] & 255](primes + 1, r, out + 4096, primes[0]);
  memcpy(out, &hash, 8);
}

// ---- a lexer with a function for each state ----

static uint8_t text[1 << 17];
typedef struct { uint32_t names, numbers, strings, signs, lines; } Counts;
typedef uint32_t State(const uint8_t *at, Counts *n, uint32_t hash);
#define STATE(name) static uint32_t name(const uint8_t *at, Counts *n, uint32_t hash)
#define MIX ((hash ^ *at) * 16777619u)
static State start;

STATE(comment) {
  if (*at == 0) TAIL start(at, n, hash);
  if (*at == '\n') TAIL start(at, n, hash);
  TAIL comment(at + 1, n, hash);
}
STATE(string) {
  if (*at == '"') { n->strings++; TAIL start(at + 1, n, MIX); }
  if (*at == '\\') TAIL string(at + 2, n, hash + 1);
  TAIL string(at + 1, n, MIX);
}
STATE(fraction) {
  if (*at >= '0' && *at <= '9') TAIL fraction(at + 1, n, hash * 10 + *at);
  n->numbers++;
  TAIL start(at, n, hash);
}
STATE(number) {
  if (*at >= '0' && *at <= '9') TAIL number(at + 1, n, hash * 10 + *at);
  if (*at == '.') TAIL fraction(at + 1, n, hash);
  n->numbers++;
  TAIL start(at, n, hash);
}
STATE(name) {
  if ((*at | 32) >= 'a' && (*at | 32) <= 'z') TAIL name(at + 1, n, MIX);
  if (*at == '_') TAIL name(at + 1, n, MIX);
  n->names++;
  TAIL start(at, n, hash);
}
STATE(start) {
  uint8_t c = *at;
  if (c == ' ') TAIL start(at + 1, n, hash);
  if (c == '\n') { n->lines++; TAIL start(at + 1, n, hash); }
  if ((c | 32) >= 'a' && (c | 32) <= 'z') TAIL name(at, n, hash);
  if (c >= '0' && c <= '9') TAIL number(at, n, hash);
  if (c == '"') TAIL string(at + 1, n, hash);
  if (c == '#') TAIL comment(at + 1, n, hash);
  if (c == 0) return hash;
  n->signs++;
  TAIL start(at + 1, n, MIX);
}

EXPORT(prepare) void prepare(void) {
  static const char *const parts[] = {"total", " = ", "count_of", "(", "12", ", ", "3.25", ")", "\n", "if ", "\"a \\\" b\"", " + ", "7001", "# what it is\n", "  ", "x"};
  uint32_t seed = 1, at = 0;
  while (at < sizeof text - 32) {
    seed = seed * 1664525 + 1013904223;
    const char *part = parts[seed >> 28];
    size_t size = strlen(part);
    memcpy(text + at, part, size);
    at += size;
  }
}

EXPORT(lexer) void lexer(void) {
  Counts n = {0};
  uint32_t hash = 2166136261u;
  for (int i = 0; i < 100; i++) hash = start(text, &n, hash);
  memcpy(out + 16, &n, sizeof n);
  memcpy(out + 48, &hash, 4);
}

#ifndef __wasm__
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
int main(int count, char **words) {
  if (count != 3) return 2;
  prepare();
  double best = 1e300;
  for (int n = atoi(words[2]); n > 0; --n) {
    struct timespec a, b;
    clock_gettime(CLOCK_MONOTONIC, &a);
    if (strcmp(words[1], "lexer")) interpreter(); else lexer();
    clock_gettime(CLOCK_MONOTONIC, &b);
    double took = (b.tv_sec - a.tv_sec) * 1e9 + (b.tv_nsec - a.tv_nsec);
    if (took < best) best = took;
  }
  uint64_t h = 14695981039346656037u;
  for (size_t k = 0; k < sizeof out; ++k) h = (h ^ out[k]) * 1099511628211u;
  printf("%.0f %llu 0\n", best, (unsigned long long)h);
  return 0;
}
#endif
