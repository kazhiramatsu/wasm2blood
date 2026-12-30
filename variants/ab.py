# Runs each workload by turns with each version, in an order that changes. Prints medians, and the change against the first version.
import random, subprocess, sys, statistics
versions = [a.split('=') for a in sys.argv[1:]]
work = ['sqlite', 'json', 'json_small', 'zstd', 'sha256', 'md5', 'crc32', 'blake3', 'matmul', 'dot8', 'mandelbrot', 'chacha20', 'lines', 'blend', 'mesh']
times = {(v, w): [] for v, _ in versions for w in work}
for turn in range(10):
    for w in work:
        for v, dir in random.sample(versions, len(versions)):
            out = subprocess.run([dir + '/blood/app/bench', w, '5'], cwd=dir, capture_output=True, text=True, check=True).stdout.split()
            times[v, w].append((int(out[0]) / 1e6, out[1]))
def count(dir, w, n):
    e = subprocess.run(['perf', 'stat', '-x,', '-e', 'instructions:u,branch-misses:u', dir + '/blood/app/bench', w, str(n)], cwd=dir, capture_output=True, text=True, check=True).stderr
    return [int(l.split(',')[0]) for l in e.splitlines() if ',' in l and l.split(',')[0].isdigit()]
for w in work:
    base = None
    for v, dir in versions:
        t = [a for a, _ in times[v, w]]
        assert len({c for u, _ in versions for _, c in times[u, w]}) == 1, w
        many, once = count(dir, w, 6), count(dir, w, 1)
        n, m = [(a - b) / 5e6 for a, b in zip(many, once)]
        mid = statistics.median(t)
        base = base or (mid, n)
        print(f'{w:10} {v:6} {mid:8.2f} ms, best {min(t):8.2f}, {n:8.1f} M instructions, {m:6.3f} M branch misses, time {mid / base[0]:.3f}, instructions {n / base[1]:.3f}')
