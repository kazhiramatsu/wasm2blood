// usage RESULT PROGRAM [ARGUMENT...]: runs a program and writes to the file RESULT how many nanoseconds it took, its peak memory
// in bytes, how many instructions the processor completed for it in user mode (0 if unknown), minor and major
// page faults, and microseconds of user and kernel CPU time.
//
// This is not part of the harness because on Linux, a program starts with the peak memory of the one that launched it. So that
// one has to be smaller than anything that is measured.
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static int64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000000LL + t.tv_nsec;
}

#ifdef __linux__
#include <linux/perf_event.h>
#include <sys/syscall.h>

static const int PEAK_UNIT = 1024;

// Counts what this process does from now on, and all that it starts. Needs `sysctl kernel.perf_event_paranoid` at 2 or less.
static int count(void) {
    struct perf_event_attr what = {.type = PERF_TYPE_HARDWARE, .size = sizeof what, .config = PERF_COUNT_HW_INSTRUCTIONS};
    what.inherit = what.exclude_kernel = what.exclude_hv = 1;
    return syscall(SYS_perf_event_open, &what, 0, -1, -1, PERF_FLAG_FD_CLOEXEC);
}
#else
static const int PEAK_UNIT = 1;

static int count(void) { return -1; }
#endif

int main(int words, char **word) {
    if (words < 3) return 2;
    int counter = count(), status;
    int64_t start = now();
    pid_t child = vfork();
    if (child == 0) {
        // Its messages are dropped.
        int nowhere = open("/dev/null", O_WRONLY);
        dup2(nowhere, 2);
        close(nowhere);
        execvp(word[2], word + 2);
        _exit(127);
    }
    struct rusage used;
    if (child < 0 || wait4(child, &status, 0, &used) != child) return 1;
    int64_t end = now();
    uint64_t instructions = 0;
    if (counter >= 0 && read(counter, &instructions, sizeof instructions) != sizeof instructions) instructions = 0;
    FILE *result = fopen(word[1], "w");
    if (!result) return 1;
    fprintf(result, "%lld %lld %llu %ld %ld %lld %lld\n", (long long)(end - start),
            (long long)used.ru_maxrss * PEAK_UNIT, (unsigned long long)instructions,
            (long)used.ru_minflt, (long)used.ru_majflt,
            used.ru_utime.tv_sec * 1000000LL + used.ru_utime.tv_usec,
            used.ru_stime.tv_sec * 1000000LL + used.ru_stime.tv_usec);
    if (fclose(result)) return 1;
    return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}
