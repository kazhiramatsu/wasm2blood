// A parser that gives up from deep inside when its input is wrong, with strings and lists to clean up on the way: how C++ programs
// use exceptions. `parser` reads lines without mistakes, and `parser_errors` lines most of which have some.
#include <stdint.h>
#include <stdexcept>
#include <string>
#include <vector>

#ifdef __wasm__
#define EXPORT(name) extern "C" __attribute__((export_name(#name)))
#else
#define EXPORT(name) extern "C"
#endif

struct SyntaxError : std::runtime_error {
  size_t at;
  SyntaxError(const std::string &what, size_t at) : std::runtime_error(what), at(at) {}
};

struct DivisionByZero : std::exception {
  const char *what() const noexcept override { return "division by zero"; }
};

struct Parser {
  const std::string &text;
  size_t at = 0;

  char peek() const { return at < text.size() ? text[at] : 0; }

  uint32_t sum() {
    uint32_t v = product();
    while (peek() == '+' || peek() == '-') v = text[at++] == '+' ? v + product() : v - product();
    return v;
  }

  uint32_t product() {
    uint32_t v = primary();
    while (peek() == '*' || peek() == '/') {
      char op = text[at++];
      uint32_t w = primary();
      if (op == '/' && w == 0) throw DivisionByZero();
      v = op == '*' ? v * w : v / w;
    }
    return v;
  }

  uint32_t primary() {
    if (peek() == '(') {
      at++;
      uint32_t v = sum();
      if (peek() != ')') throw SyntaxError("expected )", at);
      at++;
      return v;
    }
    if (peek() == '[') return largest();
    if (peek() < '0' || peek() > '9') throw SyntaxError(std::string("unexpected ") + peek(), at);
    uint32_t v = 0;
    while (peek() >= '0' && peek() <= '9') v = v * 10 + (text[at++] - '0');
    return v;
  }

  // [a,b,c] is the largest of them.
  uint32_t largest() {
    std::vector<uint32_t> all;
    do {
      at++;
      all.push_back(sum());
    } while (peek() == ',');
    if (peek() != ']') throw SyntaxError("expected ]", at);
    at++;
    uint32_t v = 0;
    for (uint32_t x : all) v = x > v ? x : v;
    return v;
  }
};

enum { LINES = 2000, ROUNDS = 20 };
static std::vector<std::string> good, bad;
static uint32_t results[1 << 16];

static uint32_t below(uint32_t n) {
  static uint32_t state = 12345;
  state ^= state << 13, state ^= state >> 17, state ^= state << 5;
  return state % n;
}

static void write(std::string &out, int depth, uint32_t mistakes) {
  uint32_t what = depth ? below(6) : 0;
  if (mistakes && !below(mistakes)) out += "?*/)"[below(4)];
  if (what < 2) {
    out += std::to_string(below(1000) + 1);
  } else if (what == 2) {
    out += '(';
    write(out, depth - 1, mistakes);
    out += ')';
  } else if (what == 3) {
    out += '[';
    for (int n = 1 + below(4); n; n--) {
      write(out, depth - 1, mistakes);
      out += n > 1 ? ',' : ']';
    }
  } else {
    write(out, depth - 1, mistakes);
    out += "+-*/"[below(4)];
    write(out, depth - 1, mistakes);
  }
}

EXPORT(prepare) void prepare() {
  for (int i = 0; i < LINES; i++) {
    good.emplace_back();
    write(good.back(), 6, 0);
    bad.emplace_back();
    write(bad.back(), 6, 12);
  }
}

static void run(const std::vector<std::string> &lines) {
  for (int round = 0; round < ROUNDS; round++) {
    for (int i = 0; i < LINES; i++) {
      uint32_t &result = results[i];
      try {
        Parser p{lines[i]};
        result = p.sum();
        if (p.at < lines[i].size()) throw SyntaxError("expected the end", p.at);
      } catch (const SyntaxError &e) {
        result = 1000000 + e.at * 100 + std::string(e.what()).size();
      } catch (const std::exception &e) {
        result = 2000000 + e.what()[0];
      }
    }
  }
}

EXPORT(parser) void parser() { run(good); }
EXPORT(parser_errors) void parser_errors() { run(bad); }
EXPORT(output) uint32_t *output() { return results; }

#ifndef __wasm__
#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>

int main(int count, char **words) {
  if (count != 3) return 2;
  prepare();
  double best = 1e300;
  for (int n = atoi(words[2]); n > 0; --n) {
    auto start = std::chrono::steady_clock::now();
    strcmp(words[1], "parser") ? parser_errors() : parser();
    best = std::min(best, std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - start).count());
  }
  uint64_t h = 14695981039346656037u;
  for (size_t k = 0; k < sizeof results; ++k) h = (h ^ ((unsigned char *)results)[k]) * 1099511628211u;
  printf("%.0f %llu 0\n", best, (unsigned long long)h);
}
#endif
