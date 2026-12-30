// Blocks of every size and alignment that come, change and go. Each keeps a pattern of its own, so that overlaps show.
#include <stdint.h>
#include <stdlib.h>

enum { BLOCKS = 256 };
static struct { unsigned char *at; unsigned size, align; } blocks[BLOCKS];
static uint32_t state = 1;

static uint32_t below(uint32_t n) {
  state ^= state << 13, state ^= state >> 17, state ^= state << 5;
  return state % n;
}
static unsigned some_size(void) {
  unsigned kind = below(100);
  return kind < 60 ? below(200) : kind < 90 ? below(4000) : kind < 97 ? below(40000) : below(300000);
}
static unsigned char pattern(unsigned i, unsigned k) { return i * 31 + k * 7 + (k >> 8); }
static void fill(unsigned i, unsigned from) {
  for (unsigned k = from; k < blocks[i].size; k++) blocks[i].at[k] = pattern(i, k);
}
static unsigned damage(unsigned i, unsigned size) {
  unsigned wrong = 0;
  for (unsigned k = 0; k < size; k++) wrong += blocks[i].at[k] != pattern(i, k);
  return wrong;
}

// Alignments are powers of two up to `most`. Returns how much went wrong.
__attribute__((export_name("stress"))) unsigned stress(int steps, unsigned most) {
  unsigned wrong = 0;
  while (steps--) {
    unsigned i = below(BLOCKS), what = below(10);
    if (!blocks[i].at) {
      unsigned size = some_size(), align = 16;
      while (align < most && below(3)) align *= 2;
      void *p = 0;
      if (what < 2) {
        p = malloc(size), align = 16;
      } else if (what < 3) {
        p = calloc(size, 1), align = 16;
        for (unsigned k = 0; p && k < size; k++) wrong += ((unsigned char *)p)[k] != 0;
      } else if (what < 6) {
        wrong += posix_memalign(&p, align, size) != 0;
      } else {
        p = aligned_alloc(align, size);
      }
      if (!p || (uintptr_t)p % align) return 1000000000;
      blocks[i].at = p, blocks[i].size = size, blocks[i].align = align;
      fill(i, 0);
    } else if (what < 3) {
      unsigned size = some_size() + 1, before = blocks[i].size;
      unsigned char *p = realloc(blocks[i].at, size);
      if (!p || (uintptr_t)p % 16) return 1000000000;
      blocks[i].at = p, blocks[i].size = size;
      wrong += damage(i, size < before ? size : before);
      fill(i, before);
    } else {
      wrong += damage(i, blocks[i].size);
      free(blocks[i].at);
      blocks[i].at = 0;
    }
  }
  return wrong;
}

__attribute__((export_name("clear"))) void clear(void) {
  for (int i = 0; i < BLOCKS; i++) free(blocks[i].at), blocks[i].at = 0;
}

// What cannot be done has to fail in the right way.
__attribute__((export_name("refuses"))) int refuses(void) {
  void *p = (void *)4;
  void *volatile huge = aligned_alloc(64, 0xfffff000u), *volatile far = aligned_alloc(0x40000000, 0xc0000000u);
  return posix_memalign(&p, 24, 8) == 28 && posix_memalign(&p, 2, 8) == 28 && p == (void *)4 && posix_memalign(&p, 64, 0xffffff00u) == 48 && !huge && !far;
}
