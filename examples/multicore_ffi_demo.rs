use quat_ram::cpu::CpuDebugger;
use quat_ram::ffi::{
    quat_cpu_free, quat_cpu_new, quat_cpu_reset, quat_ram_free, quat_ram_new, quat_ram_read,
    quat_ram_write, CQuat, FfiStatus,
};
use quat_ram::multicore::MultiCoreSystem;
use quat_ram::quat::Quat;
use quat_ram::ram::StaticQuatRam;
use std::sync::{Arc, Mutex};

fn main() {
    println!("=== [EXAMPLE 3: MULTICORE DEBUGGER + C FFI INTEROP] ===");

    let mut init_ram = StaticQuatRam::<64>::new(64).expect("valid static RAM");
    init_ram.write_quat(0, Quat::Q0).expect("NOP at 0");
    init_ram.write_quat(1, Quat::Q0).expect("NOP at 1");

    let dbg1 = Arc::new(Mutex::new(CpuDebugger::new(8)));
    let dbg2 = Arc::new(Mutex::new(CpuDebugger::new(8)));

    let mc = MultiCoreSystem;
    let (core1, core2, _final_ram) = mc
        .run_cores_program_with_debugger(init_ram, 2, Arc::clone(&dbg1), Arc::clone(&dbg2))
        .expect("multicore debugged run should succeed");

    let hist1_len = dbg1.lock().expect("lock dbg1").history.len();
    let hist2_len = dbg2.lock().expect("lock dbg2").history.len();
    println!(
        "[MULTICORE] Core1 PC={}, Core2 PC={}, trace_counts=({}, {})",
        core1.pc, core2.pc, hist1_len, hist2_len
    );

    // SAFETY: `quat_ram_new` and `quat_cpu_new` allocate heap objects owned by the caller
    // across this FFI block. All pointers are checked for null before dereferencing/passing
    // to `extern "C"` functions, no overlapping borrows exist, and both allocations are
    // freed exactly once via `quat_ram_free` and `quat_cpu_free` before `main` exits.
    unsafe {
        let ram_ptr = quat_ram_new(8);
        assert!(!ram_ptr.is_null(), "quat_ram_new returned null");

        let cpu_ptr = quat_cpu_new();
        assert!(!cpu_ptr.is_null(), "quat_cpu_new returned null");

        let write_code = quat_ram_write(ram_ptr, 2, CQuat::Q3);
        println!(
            "[FFI] quat_ram_write(addr=2, Q3) -> status={} (Ok={})",
            write_code,
            FfiStatus::Ok as i32
        );

        let mut read_val = CQuat::Q0;
        let read_code = quat_ram_read(ram_ptr, 2, &mut read_val);
        println!(
            "[FFI] quat_ram_read(addr=2) -> status={}, value={:?}",
            read_code, read_val
        );

        let reset_code = quat_cpu_reset(cpu_ptr);
        println!("[FFI] quat_cpu_reset() -> status={}", reset_code);

        quat_cpu_free(cpu_ptr);
        quat_ram_free(ram_ptr);
        println!("[FFI] Freed heap allocations cleanly via quat_cpu_free & quat_ram_free.");
    }
}