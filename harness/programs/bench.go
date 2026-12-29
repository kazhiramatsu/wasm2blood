package main

import (
	"bench/cjson"
	"bench/hash_blake3"
	"bench/hash_crc32"
	"bench/hash_md5"
	"bench/hash_sha256"
	"bench/zstd"
	"fmt"
	"os"
	"strconv"
	"time"
)

type host struct{}

func (host) Emscripten_notify_memory_growth(*zstd.Module, int32) {}

func fnv(b []byte) uint64 {
	h := uint64(14695981039346656037)
	for _, c := range b {
		h = (h ^ uint64(c)) * 1099511628211
	}
	return h
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func timed(reps int, f func()) int64 {
	best := int64(1 << 62)
	for range reps {
		t := time.Now()
		f()
		best = min(best, time.Since(t).Nanoseconds())
	}
	return best
}

func hash(reps int, memory func() []byte, p, size int32, begin func(), update func(int32), end func()) (int64, uint64) {
	best := int64(1 << 62)
	for range reps {
		buffer := memory()[p : p+16384]
		for i := range buffer {
			buffer[i] = byte(i*7 + 3)
		}
		best = min(best, timed(1, func() {
			begin()
			for range 2048 {
				update(16384)
			}
			end()
		}))
	}
	return best, fnv(memory()[p : p+size])
}

func json(file string, times int, all bool, reps int) (int64, uint64) {
	src := must(os.ReadFile(file))
	m := cjson.New()
	m.Initialize()
	s := m.Buf(int32(len(src)))
	copy(m.Memory()[s:], src)
	h := uint64(0)
	best := timed(reps, func() {
		for range times {
			r := m.Parse(s, int32(len(src)))
			h = uint64(uint32(m.Sum(r)))
			if all {
				h = h<<32 | uint64(uint32(m.Print(r)))
			}
			m.Del(r)
		}
	})
	return best, h
}

func main() {
	reps := must(strconv.Atoi(os.Args[2]))
	var best int64
	var check uint64
	switch os.Args[1] {
	case "sha256":
		m := hash_sha256.New()
		best, check = hash(reps, m.Memory, m.HashGetBuffer(), 32, func() { m.HashInit(256) }, m.HashUpdate, m.HashFinal)
	case "md5":
		m := hash_md5.New()
		best, check = hash(reps, m.Memory, m.HashGetBuffer(), 16, m.HashInit, m.HashUpdate, m.HashFinal)
	case "crc32":
		m := hash_crc32.New()
		best, check = hash(reps, m.Memory, m.HashGetBuffer(), 4, func() { m.HashInit(-306674912) }, m.HashUpdate, m.HashFinal)
	case "blake3":
		m := hash_blake3.New()
		best, check = hash(reps, m.Memory, m.HashGetBuffer(), 32, func() { m.HashInit(0) }, m.HashUpdate, func() { m.HashFinal(32) })
	case "zstd":
		src := must(os.ReadFile("data/text.zst"))
		m := zstd.New(host{})
		a := m.Malloc(int32(len(src)))
		copy(m.Memory()[a:], src)
		b := m.Malloc(33554432)
		n := int32(0)
		best = timed(reps, func() { n = m.ZSTDDecompress(b, 33554432, a, int32(len(src))) })
		check = fnv(m.Memory()[b : b+n])
	case "json":
		best, check = json("data/large.json", 1, true, reps)
	case "json_small":
		best, check = json("data/small.json", 20000, false, reps)
	}
	fmt.Println(best, check, 0)
}
