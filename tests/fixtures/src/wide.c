// Two programs for a memory with 64-bit addresses, where pointers and `long` have 64 bits as well.
#include <stddef.h>
#include <stdint.h>

#ifdef __wasm__
#define EXPORT(NAME) __attribute__((export_name(#NAME)))
// Other modules have a C library to set up.
EXPORT(_initialize) void initialize(void) {}
#else
#define EXPORT(NAME)
#endif

static uint8_t out[1 << 18] __attribute__((aligned(16)));
EXPORT(output) uint8_t *output(void) { return out; }

static uint64_t mix(uint64_t x) {
  x = (x ^ x >> 30) * 0xbf58476d1ce4e5b9u;
  x = (x ^ x >> 27) * 0x94d049bb133111ebu;
  return x ^ x >> 31;
}

// ---- pointers: an index in a tree that chance keeps in balance ----

typedef struct Node {
  struct Node *left, *right;
  uint64_t key, priority;
  long uses;
} Node;

enum { NODES = 60000 };
static Node nodes[NODES];
static long used;

static Node *insert(Node *root, uint64_t key) {
  Node **place = &root, *at;
  uint64_t priority = mix(key ^ 0x9e3779b97f4a7c15u);
  while ((at = *place) && at->priority >= priority) {
    if (at->key == key) { at->uses++; return root; }
    place = key < at->key ? &at->left : &at->right;
  }
  if (at && at->key == key) { at->uses++; return root; }
  Node *n = &nodes[used++];
  n->key = key;
  n->priority = priority;
  n->uses = 1;
  // What is below is split into what comes before the new key and what comes after it.
  Node **before = &n->left, **after = &n->right;
  *place = n;
  while (at) {
    if (at->key < key) { *before = at; before = &at->right; at = at->right; } else { *after = at; after = &at->left; at = at->left; }
  }
  *before = *after = NULL;
  return root;
}

static const Node *find(const Node *n, uint64_t key) {
  while (n && n->key != key) n = key < n->key ? n->left : n->right;
  return n;
}

EXPORT(tree) void tree(void) {
  Node *root = NULL;
  used = 0;
  for (uint64_t i = 0; i < NODES; i++) root = insert(root, mix(i) >> 8);
  uint64_t hash = 0;
  for (uint64_t i = 0; i < 4 * NODES; i++) {
    const Node *n = find(root, mix(i) >> 8);
    hash = hash * 31 + (n ? (uint64_t)n->uses + (uint64_t)(n - nodes) : 7);
  }
  // In order, without a stack: each node points to the next one while its left side is visited.
  uint64_t at = 0;
  for (Node *n = root; n;) {
    Node *l = n->left;
    if (l) {
      while (l->right && l->right != n) l = l->right;
      if (!l->right) { l->right = n; n = n->left; continue; }
      l->right = NULL;
    }
    hash = hash * 33 + n->key;
    if (at < 16384) ((uint64_t *)out)[at++] = n->key;
    n = n->right;
  }
  ((uint64_t *)out)[16384] = hash;
}

// ---- arrays: the shortest ways through a graph, with a heap ----

enum { PLACES = 30000, WAYS = 6 * PLACES };
typedef struct { long to, length; } Way;
static long first[PLACES + 1], distance[PLACES], from[WAYS], position[PLACES], heap[PLACES], heap_size;
static Way ways[WAYS];

static void rise(long i, long place) {
  while (i > 0) {
    long parent = (i - 1) / 2;
    if (distance[heap[parent]] <= distance[place]) break;
    heap[i] = heap[parent];
    position[heap[i]] = i;
    i = parent;
  }
  heap[i] = place;
  position[place] = i;
}

static long take(void) {
  long result = heap[0], last = heap[--heap_size], i = 0;
  while (2 * i + 1 < heap_size) {
    long child = 2 * i + 1;
    if (child + 1 < heap_size && distance[heap[child + 1]] < distance[heap[child]]) child++;
    if (distance[last] <= distance[heap[child]]) break;
    heap[i] = heap[child];
    position[heap[i]] = i;
    i = child;
  }
  if (heap_size) { heap[i] = last; position[last] = i; }
  position[result] = -2;
  return result;
}

EXPORT(prepare) void prepare(void) {
  for (long i = 0; i <= PLACES; i++) first[i] = 0;
  for (long w = 0; w < WAYS; w++) { from[w] = (long)(mix((uint64_t)w) % PLACES); first[from[w] + 1]++; }
  for (long i = 0; i < PLACES; i++) first[i + 1] += first[i];
  for (long i = 0; i < PLACES; i++) position[i] = first[i];
  for (long w = 0; w < WAYS; w++) {
    uint64_t r = mix((uint64_t)w + 1000000007);
    Way *way = &ways[position[from[w]]++];
    way->to = (long)(r % PLACES);
    way->length = 1 + (long)(r >> 40 & 1023);
  }
}

EXPORT(routes) void routes(void) {
  uint64_t hash = 0;
  for (long start = 0; start < 3; start++) {
    for (long i = 0; i < PLACES; i++) { distance[i] = INT64_MAX; position[i] = -1; }
    distance[start] = 0;
    heap_size = 1;
    heap[0] = start;
    position[start] = 0;
    while (heap_size) {
      long place = take();
      for (long w = first[place]; w < first[place + 1]; w++) {
        long to = ways[w].to, length = distance[place] + ways[w].length;
        if (length >= distance[to]) continue;
        distance[to] = length;
        rise(position[to] == -1 ? heap_size++ : position[to], to);
      }
    }
    for (long i = 0; i < PLACES; i++) hash = hash * 31 + (uint64_t)distance[i];
  }
  for (long i = 0; i < PLACES; i++) ((uint64_t *)out)[i] = (uint64_t)distance[i];
  ((uint64_t *)out)[PLACES] = hash;
}

#ifndef __wasm__
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
int main(int count, char **words) {
  if (count != 3) return 2;
  prepare();
  double best = 1e300;
  for (int n = atoi(words[2]); n > 0; --n) {
    struct timespec a, b;
    clock_gettime(CLOCK_MONOTONIC, &a);
    if (strcmp(words[1], "tree")) routes(); else tree();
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
