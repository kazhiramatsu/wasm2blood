//! Runs a program and reads what the kernel counted for it.

use crate::{Result, fail};
use counter::Counter;
use std::{
    io::Read,
    process::{Command, Stdio},
    time::Instant,
};

pub struct Usage {
    pub stdout: String,
    pub wall_ms: f64,
    pub peak_bytes: f64,
    /// Instructions the CPU completed, in user mode only on Linux. `None` if the machine does not tell.
    pub instructions: Option<f64>,
}

pub fn measure(command: &mut Command) -> Result<Usage> {
    let shown = format!("{:?} {:?}", command.get_program(), command.get_args().collect::<Vec<_>>());
    let counter = Counter::start();
    let start = Instant::now();
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("{shown}: {e}"))?;
    let mut stdout = String::new();
    child.stdout.take().unwrap().read_to_string(&mut stdout)?;
    let pid = child.id() as libc::pid_t;
    // Wait without collecting the process: its counters are gone once it is.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    if unsafe { libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, libc::WEXITED | libc::WNOWAIT) } != 0 {
        return fail(format!("{shown}: waitid failed"));
    }
    let wall_ms = start.elapsed().as_secs_f64() * 1e3;
    let instructions = counter.read(pid);
    let (mut status, mut usage): (libc::c_int, libc::rusage) = (0, unsafe { std::mem::zeroed() });
    if unsafe { libc::wait4(pid, &mut status, 0, &mut usage) } != pid || status != 0 {
        return fail(format!("{shown} failed (status {status:#x})\n{stdout}"));
    }
    // Linux counts in KiB.
    let unit = if cfg!(target_os = "macos") { 1.0 } else { 1024.0 };
    Ok(Usage { stdout, wall_ms, peak_bytes: usage.ru_maxrss as f64 * unit, instructions })
}

#[cfg(target_os = "macos")]
mod counter {
    pub struct Counter;

    impl Counter {
        pub fn start() -> Self {
            Counter
        }

        /// macOS counts for every process.
        pub fn read(self, pid: libc::pid_t) -> Option<f64> {
            let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
            let ok = unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, (&raw mut info).cast()) } == 0;
            (ok && info.ri_instructions > 0).then_some(info.ri_instructions as f64)
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod counter {
    use std::{
        fs::File,
        io::Read,
        os::fd::{FromRawFd, RawFd},
    };

    pub struct Counter(Option<File>);

    impl Counter {
        /// Counts user-mode instructions of this thread and of every process it starts from now on. This thread
        /// only waits, so its own share does not matter. Needs `sysctl kernel.perf_event_paranoid` of 2 or less
        /// and a machine that shows the CPU's counters.
        pub fn start() -> Self {
            const INHERIT: u64 = 1 << 1;
            const EXCLUDE_KERNEL: u64 = 1 << 5;
            const EXCLUDE_HYPERVISOR: u64 = 1 << 6;
            const INSTRUCTIONS: u64 = 1;
            // `struct perf_event_attr`: type and size, event, three unused fields, flags, two more unused fields.
            let attr: [u64; 8] = [64 << 32, INSTRUCTIONS, 0, 0, 0, INHERIT | EXCLUDE_KERNEL | EXCLUDE_HYPERVISOR, 0, 0];
            let fd = unsafe { libc::syscall(libc::SYS_perf_event_open, attr.as_ptr(), 0, -1, -1, 0) };
            Counter((fd >= 0).then(|| unsafe { File::from_raw_fd(fd as RawFd) }))
        }

        pub fn read(self, _: libc::pid_t) -> Option<f64> {
            let mut value = [0; 8];
            self.0?.read_exact(&mut value).ok()?;
            Some(u64::from_ne_bytes(value) as f64)
        }
    }
}
