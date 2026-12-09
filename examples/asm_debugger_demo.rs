use quat_ram::assembler::Assembler;
use quat_ram::cpu::{CpuDebugger, QuatCpu};
use quat_ram::error::CpuError;
use quat_ram::quat::Quat;
use quat_ram::ram::{QuatRam, Ram};

fn main() {
    println!("=== [EXAMPLE 1: TWO-PASS ASSEMBLER + RAM EXECUTION + DEBUGGER] ===");

    let source = "
        CONST STEP_VAL = 1
        START:
          ADD R0, R0, R1
          JNZ START
    ";
    println!("[INFO] Source assembly program:\n{}", source.trim());

    let assembler = Assembler;
    let program = assembler
        .assemble_program(source)
        .expect("assembly program should be valid");

    println!(
        "[INFO] Assembled into {} packed quats: {:?}",
        program.len(),
        program.iter().map(|q| q.value()).collect::<Vec<u8>>()
    );

    let mut ram = QuatRam::new(32);
    ram.write_bulk(0, &program)
        .expect("writing assembled program to RAM should succeed");
    println!(
        "[RAM] Wrote {} quats at start_addr=0 into QuatRam(capacity={})",
        program.len(),
        ram.capacity()
    );

    let mut cpu = QuatCpu::new();
    cpu.load_immediate(0, Quat::Q1).expect("valid register 0");
    cpu.load_immediate(1, Quat::Q1).expect("valid register 1");
    println!(
        "[CPU] Initial state -> PC={}, R0={}, R1={}, Z={}, O={}, H={}",
        cpu.pc,
        cpu.registers[0].value(),
        cpu.registers[1].value(),
        cpu.zero_flag,
        cpu.overflow_flag,
        cpu.halted
    );

    let mut debugger = CpuDebugger::new(16);
    debugger.add_breakpoint(4);
    println!("[DEBUGGER] Breakpoint registered at PC=4 (max_history={})", debugger.max_history);

    let run_result = cpu.run_program(&ram, Some(&mut debugger), 12);
    match run_result {
        Ok(steps) => println!("[RUN] Completed {} steps cleanly.", steps),
        Err(CpuError::BreakpointHit) => {
            println!("[RUN] Paused on breakpoint at PC={}.", cpu.pc)
        }
        Err(e) => println!("[RUN] Stopped with error: {}", e),
    }

    println!(
        "[CPU] Post-run state -> PC={}, R0={}, R1={}, R2={}, Z={}, O={}, H={}",
        cpu.pc,
        cpu.registers[0].value(),
        cpu.registers[1].value(),
        cpu.registers[2].value(),
        cpu.zero_flag,
        cpu.overflow_flag,
        cpu.halted
    );

    println!("[DEBUGGER] Recorded {} trace entries:", debugger.history.len());
    for (idx, trace) in debugger.history.iter().enumerate() {
        println!(
            "  Trace #{:02}: PC={:<2} | R=[{}, {}, {}, {}] | Z={} O={}",
            idx,
            trace.pc,
            trace.registers[0].value(),
            trace.registers[1].value(),
            trace.registers[2].value(),
            trace.registers[3].value(),
            u8::from(trace.zero_flag),
            u8::from(trace.overflow_flag)
        );
    }
}