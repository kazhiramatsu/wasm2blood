package main

import (
	"bench/cjson"
	"bench/hash_blake3"
	"bench/hash_crc32"
	"bench/hash_md5"
	"bench/hash_sha256"
	"bench/simd"
	"bench/simd_ops"
	"bench/sqlite"
	"bench/zstd"
	"encoding/binary"
	"fmt"
	"os"
	"reflect"
	"strconv"
	"strings"
	"time"
)

type host struct{}

func (host) Emscripten_notify_memory_growth(*zstd.Module, int32) {}

// What SQLite needs for a database in memory: no files, no environment, and a clock that stands still.
// Calling anything else is a nil dereference.
type sqliteEnv struct{ sqlite.EnvImports }

func (sqliteEnv) X__syscall_openat(*sqlite.Module, int32, int32, int32, int32) int32 { return -44 }
func (sqliteEnv) Emscripten_date_now(*sqlite.Module) float64                         { return 0 }
func (sqliteEnv) Emscripten_get_now(*sqlite.Module) float64                          { return 0 }
func (sqliteEnv) Emscripten_resize_heap(*sqlite.Module, int32) int32                 { return 0 }

type sqliteWASI struct {
	sqlite.Wasi_snapshot_preview1Imports
}

func (sqliteWASI) Environ_sizes_get(*sqlite.Module, int32, int32) int32     { return 52 }
func (sqliteWASI) Clock_time_get(*sqlite.Module, int32, int64, int32) int32 { return 0 }

func fnv(b []byte) uint64 { return mix(14695981039346656037, b) }

func mix(h uint64, b []byte) uint64 {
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

// sql runs a script on a fresh database in memory. The answer is a hash of every value of every row.
func sql(reps int) (int64, uint64) {
	script := must(os.ReadFile("data/queries.sql"))
	m := sqlite.NewWithWASI(sqliteWASI{}, sqliteEnv{})
	m.EmscriptenStackInit()
	m.SetStackLimits(m.EmscriptenStackGetBase(), m.EmscriptenStackGetEnd())
	m.WasmCallCtors()
	start := m.Malloc(int32(len(script)))
	copy(m.Memory()[start:], script)
	name := m.Malloc(16)
	copy(m.Memory()[name:], ":memory:\x00")
	out := m.Malloc(8)
	word := func(p int32) int32 { return int32(binary.LittleEndian.Uint32(m.Memory()[p:])) }
	h := uint64(0)
	best := timed(reps, func() {
		h = 14695981039346656037
		ok := m.Sqlite3Open(name, out) == 0
		db := word(out)
		for next := start; ok && m.Memory()[next] != 0; {
			ok = m.Sqlite3PrepareV2(db, next, -1, out, out+4) == 0
			statement := word(out)
			next = word(out + 4)
			state := int32(101)
			if statement != 0 {
				state = m.Sqlite3Step(statement)
			}
			for state == 100 {
				for c := range m.Sqlite3ColumnCount(statement) {
					text := m.Sqlite3ColumnText(statement, c)
					h = mix(h, m.Memory()[text:text+m.Sqlite3ColumnBytes(statement, c)])
				}
				state = m.Sqlite3Step(statement)
			}
			ok = ok && state == 101
			m.Sqlite3Finalize(statement)
		}
		m.Sqlite3CloseV2(db)
		if !ok {
			h = 0
		}
	})
	return best, h
}

// method finds what a module exports as `name`: mul_i64 is MulI64 in Go.
func method[F any](m any, name string) F {
	goName := ""
	for _, word := range strings.Split(name, "_") {
		goName += strings.ToUpper(word[:1]) + word[1:]
	}
	return reflect.ValueOf(m).MethodByName(goName).Interface().(F)
}

// loops runs those in simd_ops.c, each with its time and what it left.
func loops(reps int, names []string) {
	m := simd_ops.New()
	p := m.Output()
	for _, name := range names {
		run := method[func(int32)](m, name)
		run(0)
		best := timed(reps, func() { run(1000) })
		fmt.Println(name, best, fnv(m.Memory()[p:p+8192]))
	}
}

func main() {
	if os.Args[1] == "loops" {
		// The third argument is the module: always simd_ops, as wasm2go does not know relaxed SIMD.
		loops(must(strconv.Atoi(os.Args[3])), os.Args[4:])
		return
	}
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
	case "sqlite":
		best, check = sql(reps)
	case "json":
		best, check = json("data/large.json", 1, true, reps)
	case "json_small":
		best, check = json("data/small.json", 20000, false, reps)
	default:
		m := simd.New()
		m.Initialize()
		m.Prepare()
		best = timed(reps, method[func()](m, os.Args[1]))
		p := m.Output()
		check = fnv(m.Memory()[p : p+1<<18])
	}
	fmt.Println(best, check, 0)
}
