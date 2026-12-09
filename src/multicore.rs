use std::sync::{Arc, Mutex};
use std::thread;
use crate::cpu::QuatCpu;
use crate::ram::StaticQuatRam;
use crate::quat::Quat;
use crate::CpuError;
use crate::cpu::CpuDebugger;

pub struct MultiCoreSystem;

impl MultiCoreSystem {
    /// Demonstrates running two CPU cores sharing the same static RAM safely across threads.
    pub fn run_shared_ram_simulation() -> Result<(), Box<dyn std::error::Error>> {
        // Create a static RAM buffer shared safely via Arc and Mutex
        let ram = Arc::new(Mutex::new(StaticQuatRam::<64>::new(16).unwrap()));

        // Core 1 handle
        let ram_clone1 = Arc::clone(&ram);
        let handle1 = thread::spawn(move || {
            let mut cpu1 = QuatCpu::new();
            let _ = cpu1.load_immediate(0, Quat::Q2);
            
            // Lock RAM safely from thread 1
            let mut locked_ram = ram_clone1.lock().unwrap();
            let _ = locked_ram.write_quat(0, Quat::Q1); // Write instruction to RAM
        });

        // Core 2 handle
        let ram_clone2 = Arc::clone(&ram);
        let handle2 = thread::spawn(move || {
            let _cpu2 = QuatCpu::new();
            
            // Lock RAM safely from thread 2
            let locked_ram = ram_clone2.lock().unwrap();
            let _ = locked_ram.read_quat(0);
        });

        handle1.join().unwrap();
        handle2.join().unwrap();

        Ok(())
    }

    /// Runs two CPU cores executing steps against a shared `StaticQuatRam<64>`.
    pub fn run_cpu_cores_step(&self, steps_per_core: usize) -> Result<(), String> {
        let ram = Arc::new(Mutex::new(
            StaticQuatRam::<64>::new(64).map_err(|e| e.to_string())?,
        ));

        let ram1 = Arc::clone(&ram);
        let handle1 = thread::spawn(move || -> Result<(), CpuError> {
            let mut cpu1 = QuatCpu::new();
            for _ in 0..steps_per_core {
                let ram_guard = ram1.lock().map_err(|_| CpuError::InvalidAddress)?;
                cpu1.step(&*ram_guard)?;
            }
            Ok(())
        });

        let ram2 = Arc::clone(&ram);
        let handle2 = thread::spawn(move || -> Result<(), CpuError> {
            let mut cpu2 = QuatCpu::new();
            for _ in 0..steps_per_core {
                let ram_guard = ram2.lock().map_err(|_| CpuError::InvalidAddress)?;
                cpu2.step(&*ram_guard)?;
            }
            Ok(())
        });

        handle1
            .join()
            .map_err(|_| "Thread 1 panicked".to_string())?
            .map_err(|e| e.to_string())?;
        handle2
            .join()
            .map_err(|_| "Thread 2 panicked".to_string())?
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    /// Executes two CPU cores reading/writing a shared `StaticQuatRam<64>` with per-core
    /// `CpuDebugger` instances and bounded step counts.
    pub fn run_cores_program_with_debugger(
        &self,
        initial_ram: StaticQuatRam<64>,
        steps_per_core: usize,
        debugger1: Arc<Mutex<CpuDebugger>>,
        debugger2: Arc<Mutex<CpuDebugger>>,
    ) -> Result<(QuatCpu, QuatCpu, StaticQuatRam<64>), CpuError> {
        let shared_ram = Arc::new(Mutex::new(initial_ram));

        let ram1 = Arc::clone(&shared_ram);
        let dbg1 = Arc::clone(&debugger1);
        let h1 = thread::spawn(move || -> Result<QuatCpu, CpuError> {
            let mut cpu = QuatCpu::new();
            let mut guard = dbg1.lock().map_err(|_| CpuError::Halted)?;
            let ram_guard = ram1.lock().map_err(|_| CpuError::InvalidAddress)?;
            let _ = cpu.run_program(&*ram_guard, Some(&mut *guard), steps_per_core)?;
            Ok(cpu)
        });

        let ram2 = Arc::clone(&shared_ram);
        let dbg2 = Arc::clone(&debugger2);
        let h2 = thread::spawn(move || -> Result<QuatCpu, CpuError> {
            let mut cpu = QuatCpu::new();
            let mut guard = dbg2.lock().map_err(|_| CpuError::Halted)?;
            let ram_guard = ram2.lock().map_err(|_| CpuError::InvalidAddress)?;
            let _ = cpu.run_program(&*ram_guard, Some(&mut *guard), steps_per_core)?;
            Ok(cpu)
        });

        let cpu1_out = h1.join().map_err(|_| CpuError::Halted)??;
        let cpu2_out = h2.join().map_err(|_| CpuError::Halted)??;

        let final_ram = {
            let guard = shared_ram.lock().map_err(|_| CpuError::InvalidAddress)?;
            *guard
        };

        Ok((cpu1_out, cpu2_out, final_ram))
    }

    /// FFI-friendly helper that runs a single debugged step from a raw `StaticQuatRam<64>` pointer.
    ///
    /// # Safety
    /// - `ram_ptr` must be non-null, properly aligned, and point to a valid `StaticQuatRam<64>`.
    /// - The caller must ensure no concurrent mutable or immutable Rust references alias `*ram_ptr`
    ///   for the duration of this call.
    pub unsafe fn step_raw_ram_with_debugger(
        cpu: &mut QuatCpu,
        ram_ptr: *const StaticQuatRam<64>,
        debugger: &mut CpuDebugger,
        ignore_breakpoint_at_pc: bool,
    ) -> Result<(), CpuError> {
        if ram_ptr.is_null() {
            return Err(CpuError::InvalidAddress);
        }
        // SAFETY: `ram_ptr` was checked for null; caller guarantees validity, alignment,
        // and absence of conflicting mutable borrows for the lifetime of `ram_ref`.
        let ram_ref: &StaticQuatRam<64> = unsafe { &*ram_ptr };
        cpu.step_ram_debug(ram_ref, debugger, ignore_breakpoint_at_pc)
    }
}