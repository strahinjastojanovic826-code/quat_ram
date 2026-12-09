//! # Quatt CPU & RAM Library
//!
//! A library for simulating a 2-bit (Quat) based CPU and RAM architecture.
//! Each Quat represents a base-4 digit stored using 2 binary bits (00, 01, 10, 11).

pub mod cpu;
pub mod error;
pub mod quat;
pub mod ram;
pub mod ffi;
pub mod disassembler;
pub mod assembler;
pub mod multicore;

pub use cpu::QuatCpu;
pub use error::CpuError;
pub use quat::Quat;
pub use ram::{QuatRam, StaticQuatRam};

    
    


#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    use std::mem;
    use ffi::*;
    use crate::assembler::Assembler;
    use crate::multicore::MultiCoreSystem;
    use crate::ram::Ram;
    use crate::cpu::QuatInstruction;
    use crate::cpu::CpuDebugger;
    use std::sync::Mutex;
    use std::sync::Arc;

    #[test]
    fn test_quat_conversion() {
        let iterations = 1_000_000;
        let start = Instant::now();
        for _ in 0..iterations {
            let q = Quat::from_bits(1, 0).unwrap();
            let _ = q.to_bits();
            let _ = q.value();
        }
        let duration = start.elapsed();
        
        println!("\n[METRICS: Quat Conversion]");
        println!("  Iterations:     {}", iterations);
        println!("  Total time:     {:?}", duration);
        println!("  Throughput:     {:.2} conversions/sec", iterations as f64 / duration.as_secs_f64());

        let q = Quat::from_bits(1, 0).unwrap();
        assert_eq!(q, Quat::Q2);
        assert_eq!(q.to_bits(), (1, 0));
        assert_eq!(q.value(), 2);
    }

    #[test]
    fn test_cpu_add_and_carry() {
        let mut cpu = QuatCpu::new();
        cpu.load(0, 1, 1).unwrap(); 
        cpu.load(1, 0, 1).unwrap(); 

        let iterations = 500_000;
        let start = Instant::now();
        let mut carry_count = 0;
        for _ in 0..iterations {
            if cpu.add(0, 1, 2).unwrap() {
                carry_count += 1;
            }
        }
        let duration = start.elapsed();

        println!("\n[METRICS: CPU Add & Carry Evaluation]");
        println!("  Operations:     {}", iterations);
        println!("  Carry triggers: {}", carry_count);
        println!("  Throughput:     {:.2} ops/sec", iterations as f64 / duration.as_secs_f64());

        let carry = cpu.add(0, 1, 2).unwrap(); 
        assert_eq!(cpu.registers[2], Quat::Q0);
        assert!(carry);
    }

    #[test]
    fn test_ram_packing() {
        let mut ram = QuatRam::new(10);
        
        // Measure bit-packing memory efficiency
        let raw_capacity = ram.capacity();
        let actual_bytes_allocated = mem::size_of_val(&ram) + (raw_capacity / 4);
        let uncompressed_size = raw_capacity * mem::size_of::<Quat>();
        let compression_ratio = 1.0 - (actual_bytes_allocated as f64 / uncompressed_size as f64);

        println!("\n[METRICS: RAM Bit-Packing & Compression]");
        println!("  Logical Quats:        {}", raw_capacity);
        println!("  Uncompressed size:    {} bytes", uncompressed_size);
        println!("  Packed memory size:   ~{} bytes", actual_bytes_allocated);
        println!("  Memory savings ratio: {:.1}%", compression_ratio * 100.0);

        ram.write_quat(0, 3).unwrap();
        ram.write_quat(1, 1).unwrap();
        ram.write_quat(2, 2).unwrap();
        ram.write_quat(3, 0).unwrap();

        assert_eq!(ram.read_quat(0).unwrap(), Quat::Q3);
        assert_eq!(ram.read_quat(1).unwrap(), Quat::Q1);
        assert_eq!(ram.read_quat(2).unwrap(), Quat::Q2);
        assert_eq!(ram.read_quat(3).unwrap(), Quat::Q0);

        // Verify isolation safety (neighboring quats protection)
        ram.write_quat(1, 2).unwrap();
        assert_eq!(ram.read_quat(0).unwrap(), Quat::Q3);
        assert_eq!(ram.read_quat(1).unwrap(), Quat::Q2);
        assert_eq!(ram.read_quat(2).unwrap(), Quat::Q2);
    }

    #[test]
    fn test_quat_bitwise_ops_and_display() {
        let q1 = Quat::Q3; 
        let q2 = Quat::Q1; 

        let iterations = 2_000_000;
        let start = Instant::now();
        for _ in 0..iterations {
            let _ = q1 & q2;
            let _ = q1 | q2;
            let _ = q1 ^ q2;
            let _ = !q2;
        }
        let duration = start.elapsed();

        println!("\n[METRICS: Quat Bitwise Operations]");
        println!("  Batches executed: {}", iterations);
        println!("  Total ops count:  {} (4 ops per batch)", iterations * 4);
        println!("  Throughput:       {:.2} ops/sec", (iterations * 4) as f64 / duration.as_secs_f64());

        assert_eq!(q1 & q2, Quat::Q1);
        assert_eq!(q1 | q2, Quat::Q3);
        assert_eq!(q1 ^ q2, Quat::Q2);
        assert_eq!(!q2, Quat::Q2);
        assert_eq!(format!("{}", Quat::Q2), "10");
    }

    #[test]
    fn test_cpu_logic_ops() {
        let mut cpu = QuatCpu::new();
        cpu.load(0, 1, 1).unwrap(); 
        cpu.load(1, 0, 1).unwrap(); 

        let iterations = 500_000;
        let start = Instant::now();
        for _ in 0..iterations {
            cpu.and_regs(0, 1, 2).unwrap();
            cpu.not_reg(1, 3).unwrap();
        }
        let duration = start.elapsed();

        println!("\n[METRICS: CPU Logic Instructions]");
        println!("  Cycles evaluated: {}", iterations);
        println!("  Instruction rate: {:.2} inst/sec", (iterations * 2) as f64 / duration.as_secs_f64());

        cpu.and_regs(0, 1, 2).unwrap();
        assert_eq!(cpu.registers[2], Quat::Q1);
        cpu.not_reg(1, 3).unwrap();
        assert_eq!(cpu.registers[3], Quat::Q2);
    }

    #[test]
    fn test_static_ram() {
        let mut s_ram = StaticQuatRam::<4>::new(8).unwrap(); 
        
        let start = Instant::now();
        let iterations = 100_000;
        for _ in 0..iterations {
            s_ram.write_quat(5, Quat::Q3).unwrap();
            let _ = s_ram.read_quat(5).unwrap();
        }
        let duration = start.elapsed();

        println!("\n[METRICS: Static Stack-Allocated RAM]");
        println!("  Stack buffer size: {} bytes", mem::size_of_val(&s_ram));
        println!("  Access cycles:     {}", iterations * 2);
        println!("  Access throughput: {:.2} operations/sec", (iterations * 2) as f64 / duration.as_secs_f64());

        assert_eq!(s_ram.read_quat(5).unwrap(), Quat::Q3);
    }

    #[test]
    fn test_quat_add_sub_operators() {
        let q1 = Quat::Q2;
        let q2 = Quat::Q1;

        let iterations = 1_000_000;
        let start = Instant::now();
        for _ in 0..iterations {
            let _ = q1 + q2;
            let _ = Quat::Q3 + Quat::Q1;
            let _ = q1 - q2;
            let _ = Quat::Q0 - Quat::Q1;
        }
        let duration = start.elapsed();

        println!("\n[METRICS: Quat Operator Overloading (Mod-4 Arithmetic)]");
        println!("  Arithmetic rounds: {}", iterations);
        println!("  Throughput:        {:.2} calc/sec", (iterations * 4) as f64 / duration.as_secs_f64());

        assert_eq!(q1 + q2, Quat::Q3);
        assert_eq!(Quat::Q3 + Quat::Q1, Quat::Q0);
        assert_eq!(q1 - q2, Quat::Q1);
        assert_eq!(Quat::Q0 - Quat::Q1, Quat::Q3);
    }

    #[test]
    fn test_cpu_sub_and_borrow() {
        let mut cpu = QuatCpu::new();
        cpu.load(0, 0, 1).unwrap();
        cpu.load(1, 1, 1).unwrap();

        let iterations = 500_000;
        let start = Instant::now();
        let mut borrow_count = 0;
        for _ in 0..iterations {
            if cpu.sub(0, 1, 2).unwrap() {
                borrow_count += 1;
            }
        }
        let duration = start.elapsed();

        println!("\n[METRICS: CPU Subtraction & Borrow Flag]");
        println!("  Operations evaluated: {}", iterations);
        println!("  Borrow triggers:      {}", borrow_count);
        println!("  Throughput:           {:.2} ops/sec", iterations as f64 / duration.as_secs_f64());

        let borrow = cpu.sub(0, 1, 2).unwrap();
        assert_eq!(cpu.registers[2], Quat::Q2);
        assert!(borrow, "Borrow should be true on underflow");
    }

    #[test]
    fn test_stress_million_quats_ram() {
        let count: usize = 1_000_000;
        
        let start_alloc = Instant::now();
        let mut ram = QuatRam::new(count);
        let alloc_duration = start_alloc.elapsed();

        let start_write = Instant::now();
        for i in 0..count {
            let val = match i % 4 {
                0 => Quat::Q0,
                1 => Quat::Q1,
                2 => Quat::Q2,
                _ => Quat::Q3,
            };
            ram.write_quat(i, val).unwrap();
        }
        let write_duration = start_write.elapsed();

        let start_read = Instant::now();
        for i in (0..count).step_by(10) {
            let _ = ram.read_quat(i).unwrap();
        }
        let read_duration = start_read.elapsed();

        let compressed_bytes = count / 4;
        println!("\n[METRICS: 1M Quats RAM Stress & Throughput]");
        println!("  Total capacity:     {} quats", count);
        println!("  Memory allocated:   {} bytes ({:.2} MB)", compressed_bytes, compressed_bytes as f64 / 1_048_576.0);
        println!("  Allocation speed:   {:?}", alloc_duration);
        println!("  Sequential write:   {:.2} M quats/sec", count as f64 / write_duration.as_secs_f64());
        println!("  Sampled read speed: {:.2} reads/sec", (count / 10) as f64 / read_duration.as_secs_f64());

        assert_eq!(ram.capacity(), count);
        assert_eq!(ram.read_quat(0).unwrap(), Quat::Q0);
        assert_eq!(ram.read_quat(500_001).unwrap(), Quat::Q1);
        assert_eq!(ram.read_quat(999_999).unwrap(), Quat::Q3);
    }

    #[test]
    fn test_cpu_ram_execution_cycle() {
        let mut ram = QuatRam::new(4);
        let mut cpu = QuatCpu::new();

        ram.write_quat(0, Quat::Q1).unwrap();
        ram.write_quat(1, Quat::Q3).unwrap();

        cpu.registers[0] = Quat::Q1;
        cpu.registers[1] = Quat::Q2;

        let iterations = 100_000;
        let start = Instant::now();
        for _ in 0..iterations {
            cpu.pc = 0;
            let _ = cpu.step(&ram);
            let _ = cpu.step(&ram);
        }
        let duration = start.elapsed();

        println!("\n[METRICS: CPU Execution Cycle & IPS]");
        println!("  Full cycles run:  {}", iterations);
        println!("  Total steps:      {}", iterations * 2);
        println!("  Cycle frequency:  {:.2} cycles/sec", iterations as f64 / duration.as_secs_f64());
        println!("  Avg step latency: {:?}", duration / (iterations * 2));

        cpu.pc = 0;
        cpu.step(&ram).unwrap();
        assert_eq!(cpu.registers[0], Quat::Q3);
        assert_eq!(cpu.pc, 1);

        cpu.step(&ram).unwrap();
        assert_eq!(cpu.pc, 5);
    }

    #[test]
    fn test_out_of_bounds_errors() {
        let iterations = 500_000;
        let mut ram = QuatRam::new(4);
        let mut cpu = QuatCpu::new();

        let start = Instant::now();
        for _ in 0..iterations {
            let _ = ram.read_quat(4);
            let _ = cpu.load(4, 0, 1);
        }
        let duration = start.elapsed();

        println!("\n[METRICS: Error Guard & Bounds Checking Overhead]");
        println!("  Checks performed: {}", iterations * 2);
        println!("  Guard overhead:   {:.2} checks/sec", (iterations * 2) as f64 / duration.as_secs_f64());

        assert_eq!(ram.read_quat(4), Err(CpuError::InvalidAddress));
        assert_eq!(ram.write_quat(10, Quat::Q1), Err(CpuError::InvalidAddress));
        assert_eq!(cpu.load(4, 0, 1), Err(CpuError::InvalidRegister));
        assert_eq!(cpu.add(0, 5, 1), Err(CpuError::InvalidRegister));
    }

    #[test]
    fn test_ffi_interface() {
        let iterations = 50_000;
        let start = Instant::now();
        
        unsafe {
            for _ in 0..iterations {
                let ram_ptr = quat_ram_new(8);
                let _ = quat_ram_write(ram_ptr, 2, CQuat::Q2);
                let mut out_quat = CQuat::Q0;
                let _ = quat_ram_read(ram_ptr, 2, &mut out_quat);
                let cpu_ptr = quat_cpu_new();
                let _ = quat_cpu_step(cpu_ptr, ram_ptr);
                quat_ram_free(ram_ptr);
                quat_cpu_free(cpu_ptr);
            }
        }
        let duration = start.elapsed();

        println!("\n[METRICS: FFI Interop Overhead]");
        println!("  FFI cycles:     {}", iterations);
        println!("  FFI throughput: {:.2} cycles/sec", iterations as f64 / duration.as_secs_f64());

        unsafe {
            let ram_ptr = quat_ram_new(8);
            assert!(!ram_ptr.is_null());
            let res_write = quat_ram_write(ram_ptr, 2, CQuat::Q2);
            assert_eq!(res_write, 0);

            let mut out_quat = CQuat::Q0;
            let res_read = quat_ram_read(ram_ptr, 2, &mut out_quat);
            assert_eq!(res_read, 0);
            assert_eq!(out_quat, CQuat::Q2);

            let cpu_ptr = quat_cpu_new();
            assert!(!cpu_ptr.is_null());
            let res_step = quat_cpu_step(cpu_ptr, ram_ptr);
            assert_eq!(res_step, 0);

            quat_ram_free(ram_ptr);
            quat_cpu_free(cpu_ptr);
        }
    }
 
    #[test]
fn test_assembler_parsing() {
    let source = "
        ; Test script comment
        NOP
        ADD
        SUB
        JUMP
    ";
    let quats = Assembler::assemble(source).unwrap();
    assert_eq!(quats.len(), 4);
    assert_eq!(quats[0], Quat::Q0);
    assert_eq!(quats[1], Quat::Q1);
    assert_eq!(quats[2], Quat::Q2);
    assert_eq!(quats[3], Quat::Q3);
}

#[test]
fn test_cpu_load_immediate() {
    let mut cpu = QuatCpu::new();
    cpu.load_immediate(0, Quat::Q3).unwrap();
    assert_eq!(cpu.registers[0], Quat::Q3);
}

#[test]
fn test_multicore_simulation() {
    let result = MultiCoreSystem::run_shared_ram_simulation();
    assert!(result.is_ok());
}

#[test]
    fn test_ram_bulk_and_static_bounds() {
        let mut ram = QuatRam::new(16);
        let payload = [Quat::Q0, Quat::Q1, Quat::Q2, Quat::Q3, Quat::Q1, Quat::Q2];

        let iterations = 100_000;
        let start = Instant::now();
        for _ in 0..iterations {
            ram.write_bulk(2, &payload).unwrap();
            let _ = ram.read_bulk(2, payload.len()).unwrap();
        }
        let duration = start.elapsed();

        println!("\n[METRICS: RAM Bulk Read/Write]");
        println!("  Iterations:  {}", iterations);
        println!("  Total time:  {:?}", duration);
        println!(
            "  Throughput:  {:.2} batches/sec",
            iterations as f64 / duration.as_secs_f64()
        );

        let read_back = ram.read_bulk(2, payload.len()).unwrap();
        assert_eq!(read_back, payload);

        let mut s_ram = StaticQuatRam::<4>::new(8).unwrap();
        assert_eq!(
            s_ram.write_quat(8, Quat::Q1),
            Err(CpuError::InvalidAddress)
        );
        assert_eq!(ram.write_bulk(14, &payload), Err(CpuError::InvalidAddress));
    }

    #[test]
    fn test_quat_rotations_compare_and_cpu_decode_halt() {
        let q = Quat::Q2;
        assert!(q.eq_quat(Quat::Q2));
        assert!(!q.eq_quat(Quat::Q1));
        assert_eq!(Quat::Q1.rotl_quat(1), Quat::Q2);
        assert_eq!(Quat::Q2.rotr_quat(1), Quat::Q1);

        let mut cpu = QuatCpu::new();
        cpu.load_immediate(0, Quat::Q2).unwrap();
        cpu.load_immediate(1, Quat::Q2).unwrap();
        assert!(cpu.cmp_regs(0, 1).unwrap());
        assert!(cpu.zero_flag);

        let iterations = 500_000;
        let start = Instant::now();
        for _ in 0..iterations {
            cpu.rotl_reg(0, 2, 1).unwrap();
            let _ = cpu.cmp_regs(0, 1).unwrap();
        }
        let duration = start.elapsed();

        println!("\n[METRICS: Quat Rotations & Register Compare]");
        println!("  Iterations:  {}", iterations);
        println!("  Total time:  {:?}", duration);
        println!(
            "  Throughput:  {:.2} pairs/sec",
            iterations as f64 / duration.as_secs_f64()
        );

        let mut ram = QuatRam::new(4);
        ram.write_quat(0, Quat::Q1).unwrap();
        let decoded = cpu.decode_next(&ram).unwrap();
        assert_eq!(
            decoded,
            QuatInstruction::Add {
                src1: 0,
                src2: 1,
                dest: 0
            }
        );

        cpu.halt();
        assert!(cpu.halted);
        assert_eq!(cpu.step(&ram), Err(CpuError::Halted));
    }

    #[test]
    fn test_assembler_labels_disassembler_debugger_and_serialization() {
        let script = "
            ; Start program
            START: NOP ; inline comment
            ADD
            SUB
            JUMP
        ";
        let assembler = Assembler;
        let quats = assembler.assemble_with_labels(script).unwrap();
        assert_eq!(quats, vec![Quat::Q0, Quat::Q1, Quat::Q2, Quat::Q3]);

        let mut ram = QuatRam::new(16);
        ram.write_bulk(0, &quats).unwrap();

        let disasm = crate::disassembler::disassemble_to_string(&ram, 4);
        assert!(disasm.contains("0: NOP"));
        assert!(disasm.contains("3: JNZ"));

        let mut cpu = QuatCpu::new();
        cpu.load_immediate(0, Quat::Q2).unwrap();
        cpu.load_immediate(1, Quat::Q1).unwrap();

        let mut debugger = CpuDebugger::new(8);
        debugger.add_breakpoint(1);

        let iterations = 100_000;
        let start = Instant::now();
        for _ in 0..iterations {
            cpu.reset();
            cpu.load_immediate(0, Quat::Q2).unwrap();
            cpu.load_immediate(1, Quat::Q1).unwrap();
            let _ = cpu.step_with_debugger(&ram, &mut debugger, false).unwrap();
            let snap = cpu.to_bytes();
            cpu = QuatCpu::from_bytes(&snap).unwrap();
        }
        let duration = start.elapsed();

        println!("\n[METRICS: Debugger + CPU Snapshot Roundtrip]");
        println!("  Iterations:  {}", iterations);
        println!("  Total time:  {:?}", duration);
        println!(
            "  Throughput:  {:.2} cycles/sec",
            iterations as f64 / duration.as_secs_f64()
        );

        let ram_bytes = ram.to_bytes();
        let restored_ram = QuatRam::from_bytes(16, &ram_bytes).unwrap();
        assert_eq!(restored_ram.read_bulk(0, 4).unwrap(), quats);
    }

    #[test]
fn test_beta_quat_alu_and_memory_benchmark() {
    assert_eq!(Quat::Q2.mul_quat(Quat::Q3), Quat::Q2);
    assert_eq!(Quat::Q3.div_quat(Quat::Q2).unwrap(), Quat::Q1);
    assert_eq!(Quat::Q3.rem_quat(Quat::Q2).unwrap(), Quat::Q1);
    assert_eq!(Quat::Q1.nand_quat(Quat::Q3), Quat::Q2);
    assert_eq!(Quat::Q0.nor_quat(Quat::Q0), Quat::Q3);
    assert_eq!(Quat::Q2.xnor_quat(Quat::Q2), Quat::Q3);
    assert_eq!(Quat::Q1.min_quat(Quat::Q3), Quat::Q1);
    assert_eq!(Quat::Q1.max_quat(Quat::Q3), Quat::Q3);
    assert!(Quat::Q2.div_quat(Quat::Q0).is_err());
    assert!(Quat::Q2.rem_quat(Quat::Q0).is_err());

    let mut cpu = QuatCpu::new();
    let mut ram = QuatRam::new(32);
    cpu.load_immediate(0, Quat::Q2).unwrap();
    cpu.load_immediate(1, Quat::Q3).unwrap();

    let iterations = 500_000;
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = cpu.mul_regs(0, 1, 2).unwrap();
        let _ = cpu.div_regs(2, 1, 3).unwrap();
        cpu.nand_regs(0, 1, 2).unwrap();
        cpu.store_to_ram(&mut ram, 4, 2).unwrap();
        cpu.load_from_ram(&ram, 4, 3).unwrap();
    }
    let duration = start.elapsed();

    println!("\n[METRICS: Beta Quat ALU & RAM Load/Store]");
    println!("  Iterations:       {}", iterations);
    println!("  Total ops:        {} (5 ops per iteration)", iterations * 5);
    println!("  Total time:       {:?}", duration);
    println!(
        "  Throughput:       {:.2} ops/sec",
        (iterations * 5) as f64 / duration.as_secs_f64()
    );

    assert_eq!(cpu.registers[3], Quat::Q1);
}

#[test]
fn test_beta_assembler_and_ram_execution_benchmark() {
    let asm = Assembler;
    let source = "
        CONST TARGET = 0
        START:
          ADD R0, R0, R1
          JNZ START
    ";
    let program = asm.assemble_program(source).unwrap();
    assert!(!program.is_empty());

    let mut ram = QuatRam::new(32);
    ram.write_bulk(0, &program).unwrap();

    let iterations = 100_000;
    let start = Instant::now();
    let mut total_steps = 0usize;

    for _ in 0..iterations {
        let mut cpu = QuatCpu::new();
        cpu.load_immediate(0, Quat::Q1).unwrap();
        cpu.load_immediate(1, Quat::Q1).unwrap();
        let mut dbg = CpuDebugger::new(8);
        let ran = cpu.run_program(&ram, Some(&mut dbg), 4).unwrap();
        total_steps += ran;
    }
    let duration = start.elapsed();

    println!("\n[METRICS: Two-Pass Assembler + RAM Program Execution]");
    println!("  Iterations:       {}", iterations);
    println!("  Total steps:      {}", total_steps);
    println!("  Total time:       {:?}", duration);
    println!(
        "  Throughput:       {:.2} runs/sec ({:.2} steps/sec)",
        iterations as f64 / duration.as_secs_f64(),
        total_steps as f64 / duration.as_secs_f64()
    );

    assert!(total_steps > 0);
}

#[test]
fn test_beta_multicore_and_ffi_benchmark() {
    let mc = MultiCoreSystem;
    let mut init_ram = StaticQuatRam::<64>::new(64).unwrap();
    init_ram.write_quat(0, Quat::Q0).unwrap(); // NOP

    let iterations = 10_000;
    let start = Instant::now();

    for _ in 0..iterations {
        let dbg1 = Arc::new(Mutex::new(CpuDebugger::new(4)));
        let dbg2 = Arc::new(Mutex::new(CpuDebugger::new(4)));
        let (_c1, _c2, _final_ram) = mc
            .run_cores_program_with_debugger(init_ram, 2, dbg1, dbg2)
            .unwrap();

        // SAFETY: `quat_ram_new` and `quat_cpu_new` return valid heap-allocated
        // non-null pointers that are exclusively used here and freed before the next loop iteration.
        unsafe {
            let ram_ptr = quat_ram_new(16);
            assert!(!ram_ptr.is_null());
            let cpu_ptr = quat_cpu_new();
            assert!(!cpu_ptr.is_null());

            let status_reset = quat_cpu_reset(cpu_ptr);
            assert_eq!(status_reset, FfiStatus::Ok as i32);

            let mut out_q = CQuat::Q0;
            let status_read = quat_ram_read_bulk(ram_ptr, 0, &mut out_q, 1);
            assert_eq!(status_read, FfiStatus::Ok as i32);

            quat_cpu_free(cpu_ptr);
            quat_ram_free(ram_ptr);
        }
    }
    let duration = start.elapsed();

    println!("\n[METRICS: Multicore Debugger + Beta FFI Roundtrip]");
    println!("  Iterations:       {}", iterations);
    println!("  Total time:       {:?}", duration);
    println!(
        "  Throughput:       {:.2} cycles/sec",
        iterations as f64 / duration.as_secs_f64()
    );
}

}