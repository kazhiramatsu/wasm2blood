// The programs of `objects.wat` in C, to measure native speed. Here, memory is given back by hand: `free` for the trees, and all at once
// for what lives until the end of a program.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static uint64_t out[1 << 15];

static uint64_t mix(uint64_t x) {
  x = (x ^ x >> 30) * 0xbf58476d1ce4e5b9u;
  x = (x ^ x >> 27) * 0x94d049bb133111ebu;
  return x ^ x >> 31;
}

// ---- trees ----

typedef struct Node { struct Node *left, *right; } Node;

static Node *grow(int depth) {
  Node *n = malloc(sizeof *n);
  n->left = depth ? grow(depth - 1) : NULL;
  n->right = depth ? grow(depth - 1) : NULL;
  return n;
}
static uint32_t count(const Node *n) { return n->left ? 1 + count(n->left) + count(n->right) : 1; }
static void drop(Node *n) {
  if (n->left) { drop(n->left); drop(n->right); }
  free(n);
}

static void trees(void) {
  Node *lasting = grow(14);
  int at = 0;
  for (int depth = 4; depth <= 14; depth += 2) {
    uint32_t sum = 0;
    for (int i = 0; i < 1 << (18 - depth); i++) {
      Node *n = grow(depth);
      sum += count(n);
      drop(n);
    }
    out[at++] = sum;
  }
  out[at] = count(lasting);
  drop(lasting);
}

// ---- memory that is given back at once ----

static char pool[1 << 25];
static size_t pooled;
static void *take(size_t size) {
  void *result = pool + pooled;
  pooled += (size + 7) & ~(size_t)7;
  if (pooled > sizeof pool) abort();
  return result;
}

// ---- formulas ----

typedef struct Formula Formula;
typedef struct { uint64_t (*evaluate)(const Formula *, const uint64_t *); const Formula *(*simplify)(const Formula *); } Methods;
struct Formula {
  const Methods *class;
  union { uint64_t value; int index; struct { const Formula *a, *b; }; };
};

static uint64_t evaluate(const Formula *f, const uint64_t *values) { return f->class->evaluate(f, values); }
static const Formula *simplify(const Formula *f) { return f->class->simplify(f); }
static uint64_t constant_evaluate(const Formula *f, const uint64_t *values) { return (void)values, f->value; }
static uint64_t variable_evaluate(const Formula *f, const uint64_t *values) { return values[f->index]; }
static uint64_t sum_evaluate(const Formula *f, const uint64_t *values) { return evaluate(f->a, values) + evaluate(f->b, values); }
static uint64_t product_evaluate(const Formula *f, const uint64_t *values) { return evaluate(f->a, values) * evaluate(f->b, values); }
static const Formula *same(const Formula *f) { return f; }
static const Formula *sum_simplify(const Formula *f);
static const Formula *product_simplify(const Formula *f);
static const Methods constants = {constant_evaluate, same}, variables = {variable_evaluate, same}, sums = {sum_evaluate, sum_simplify},
                     products = {product_evaluate, product_simplify};

static const Formula *new_constant(uint64_t value) {
  Formula *f = take(sizeof *f);
  f->class = &constants;
  f->value = value;
  return f;
}
static const Formula *new_pair(const Methods *class, const Formula *a, const Formula *b) {
  Formula *f = take(sizeof *f);
  f->class = class;
  f->a = a;
  f->b = b;
  return f;
}
static int is(const Formula *f, uint64_t value) { return f->class == &constants && f->value == value; }
static const Formula *sum_simplify(const Formula *f) {
  const Formula *a = simplify(f->a), *b = simplify(f->b);
  if (a->class == &constants && b->class == &constants) return new_constant(a->value + b->value);
  if (is(a, 0)) return b;
  if (is(b, 0)) return a;
  return new_pair(&sums, a, b);
}
static const Formula *product_simplify(const Formula *f) {
  const Formula *a = simplify(f->a), *b = simplify(f->b);
  if (a->class == &constants && b->class == &constants) return new_constant(a->value * b->value);
  if (is(a, 0) || is(b, 0)) return new_constant(0);
  if (is(a, 1)) return b;
  if (is(b, 1)) return a;
  return new_pair(&products, a, b);
}

static const Formula *make(uint64_t seed, int depth) {
  uint64_t r = mix(seed);
  if (!depth || !(r & 7)) {
    if (r & 24) return new_constant(r >> 8 & 3);
    Formula *f = take(sizeof *f);
    f->class = &variables;
    f->index = (int)(r >> 8 & 15);
    return f;
  }
  const Formula *a = make(seed * 2 + 1, depth - 1), *b = make(seed * 2 + 2, depth - 1);
  return new_pair(r & 32 ? &products : &sums, a, b);
}

static void formulas(void) {
  uint64_t values[16] = {0};
  for (int n = 0; n < 64; n++) {
    pooled = 0;
    const Formula *f = make((uint64_t)n + 1, 12), *g = simplify(f);
    uint64_t x = 0;
    for (int i = 0; i < 24; i++) {
      values[i & 15] = mix((uint64_t)(i + n));
      x = x * 31 + evaluate(f, values) - evaluate(g, values) * 3;
    }
    out[n] = x;
  }
}

// ---- words ----

typedef struct { uint32_t length; uint16_t letters[]; } String;
typedef struct Entry { const String *key; uint32_t hash, uses; struct Entry *next; } Entry;
static Entry **entries;
static uint32_t places, size;

static String *word(uint64_t number) {
  uint64_t r = mix(number);
  uint32_t length = 2 + (uint32_t)(r & 7);
  String *s = take(sizeof *s + 2 * length);
  s->length = length;
  for (uint32_t i = 0; i < length; i++) {
    r >>= 5;
    s->letters[i] = (uint16_t)(97 + (uint32_t)r % 26);
  }
  return s;
}
static uint32_t hash(const String *s) {
  uint32_t h = 0;
  for (uint32_t i = 0; i < s->length; i++) h = h * 31 + s->letters[i];
  return h ^ h >> 16;
}
static Entry **new_entries(uint32_t count) { return memset(take(count * sizeof(Entry *)), 0, count * sizeof(Entry *)); }

static void use(const String *key) {
  uint32_t h = hash(key), at = h & (places - 1);
  for (Entry *e = entries[at]; e; e = e->next) {
    if (e->hash == h && e->key->length == key->length && !memcmp(e->key->letters, key->letters, 2 * key->length)) { e->uses++; return; }
  }
  Entry *e = take(sizeof *e);
  *e = (Entry){key, h, 1, entries[at]};
  entries[at] = e;
  if (++size * 4 <= places * 3) return;
  Entry **wide = new_entries(places * 2);
  for (uint32_t i = 0; i < places; i++) {
    for (Entry *next, *old = entries[i]; old; old = next) {
      next = old->next;
      Entry **to = &wide[old->hash & (places * 2 - 1)];
      old->next = *to;
      *to = old;
    }
  }
  entries = wide;
  places *= 2;
}

static void words(void) {
  pooled = size = 0;
  entries = new_entries(places = 16);
  for (uint64_t i = 0; i < 400000; i++) {
    uint64_t r = mix(i);
    use(word((r & 0x7fff) >> (r >> 20 & 7)));
  }
  out[32767] = size;
  memset(out, 0, 131072);
  for (uint32_t i = 0; i < places; i++) {
    uint64_t r = 0;
    for (const Entry *e = entries[i]; e; e = e->next) r += (uint64_t)e->hash * e->uses;
    out[i & 16383] = r + 31 * out[i & 16383];
  }
}

int main(int argc, char **argv) {
  if (argc != 3) return 2;
  void (*run)(void) = !strcmp(argv[1], "trees") ? trees : !strcmp(argv[1], "formulas") ? formulas : words;
  double best = 1e300;
  for (int n = atoi(argv[2]); n > 0; --n) {
    struct timespec a, b;
    clock_gettime(CLOCK_MONOTONIC, &a);
    run();
    clock_gettime(CLOCK_MONOTONIC, &b);
    double took = (b.tv_sec - a.tv_sec) * 1e9 + (b.tv_nsec - a.tv_nsec);
    if (took < best) best = took;
  }
  uint64_t h = 14695981039346656037u;
  for (size_t k = 0; k < sizeof out; ++k) h = (h ^ ((uint8_t *)out)[k]) * 1099511628211u;
  printf("%.0f %llu 0\n", best, (unsigned long long)h);
  return 0;
}
