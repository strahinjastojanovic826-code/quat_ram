# Quat RAM and CPU Library

A lightweight, high-performance Rust library for simulating a RAM and CPU architecture operating on **quats** (2-bit values representing 4 states: `0` to `3`).

Designed to be hardware-agnostic, crash-proof, and fully optimized using ultra-fast bitwise operations.

---

## 🚀 Features

* **Bitwise Efficiency:** Packs 4 quats into a single standard 8-bit byte (`u8`) with zero storage waste.
* **Cross-Language FFI:** Native C-compatible exports enabling seamless integration into C, C++, and C# applications.
* **Crash-Proof Design:** Uses Rust's `Result<T, CpuError>` for explicit error handling, eliminating runtime panics.
* **Static & Heap Allocation:** Supports both heap-allocated `QuatRam` and stack-allocated `StaticQuatRam` for embedded environments.
* **Arithmetic & Logic Operators:** Implements native Rust operator overloads (`+`, `-`, `&`, `|`, `^`, `!`) directly on the `Quat` type.
* **Unified Memory Abstraction:** Unified `Ram` trait enabling seamless interchangeability between heap-allocated and stack-allocated memory modules.
* **Execution Tracing:** Built-in CPU state tracing (`trace()`) for effortless step-by-step debugging and execution monitoring.
* **Bulk Memory Operations:** High-performance range manipulation methods (such as `memset`) for efficient buffer management.
* **Text Assembler:** Built-in parser (`assembler.rs`) for converting human-readable instructions (`NOP`, `ADD`, `SUB`, `JUMP`) directly into `Quat` machine code.
* **Immediate Addressing:** Direct constant loading into CPU registers via `load_immediate()`.
* **Multi-Core Thread Safety:** Safe multi-threaded CPU execution sharing `StaticQuatRam` utilizing `Arc<Mutex<T>>` architecture.
* **Instruction Decoding & Halt Control:** Separates decoding (`QuatInstruction`, `decode_next`) from execution (`execute`) over generic `Ram` implementations, with explicit `halted` state and `CpuError::Halted`.
* **Extended Quaternary Logic & Flags:** Adds 2-bit rotations (`rotl_quat`, `rotr_quat`), register comparison (`cmp_regs`), and unified `zero_flag` / `overflow_flag` updates across ALU operations.
* **Labels & Disassembly Output:** Supports label syntax and inline `;` comments in `Assembler::assemble_with_labels`, alongside string disassembly via `disassemble_to_string`.
* **Breakpoints & Step History (`CpuDebugger`):** Tracks recent `CpuTrace` snapshots and supports address breakpoints during stepped execution.
* **State Serialization & Restore:** Provides compact byte serialization and restoration (`to_bytes` / `from_bytes`) for `QuatRam`, `StaticQuatRam`, and `QuatCpu`.
* **Expanded FFI Status & Controls:** Introduces `FfiStatus` error codes and C-ABI functions for bulk RAM writes, CPU reset, and halt state inspection/control.
* **Property-Based Testing:** Randomized invariant checks (`proptest`) verifying `Quat` arithmetic, RAM bounds and isolation, CPU snapshot/trace roundtrips, and FFI behavior.
* **Two-Pass Assembler & Labels:** Supports constants, named labels, and inline `;` comments in `Assembler::assemble_with_labels`, paired with string disassembly via `disassemble_to_string`.
* **Multi-Core Execution & Debugging:** Coordinates multi-core execution over shared memory (`MultiCoreSystem`) alongside `CpuDebugger` breakpoints and step trace history.
* **Extended C/C#/FFI Controls:** Exposes `FfiStatus` error codes and `extern "C"` functions for bulk RAM writes, CPU reset, and halt-state inspection.
* **Runnable Demos & Safety Docs:** Provides end-to-end examples (`examples/`) and dedicated `Safety.md` documentation covering `unsafe` contracts, aliasing rules, and `FfiStatus` handling.

---

### QuatRam & QuatCpu FFI Safety Overview

`quat_ram/src/ffi.rs` exposes a C-compatible (`extern "C"`) interface for allocating, freeing, reading, writing, and stepping quaternary RAM (`QuatRam`) and CPU (`QuatCpu`) instances (`quat_ram_new`, `quat_ram_free`, `quat_ram_write`, `quat_ram_read`, `quat_ram_write_bulk`, `quat_cpu_new`, `quat_cpu_free`, `quat_cpu_step`, `quat_cpu_get_register`, `quat_cpu_reset`, `quat_cpu_halt`, `quat_cpu_is_halted`).

- **RAM API**: Creates/frees heap-boxed `QuatRam` pointers, writes single or bulk `CQuat` values (`quat_ram_write`, `quat_ram_write_bulk`), and reads single `CQuat` values (`quat_ram_read`).
- **CPU API**: Creates/frees heap-boxed `QuatCpu` pointers, advances execution (`quat_cpu_step`), reads registers `0..4` (`quat_cpu_get_register`), resets or halts the CPU (`quat_cpu_reset`, `quat_cpu_halt`), and queries halted state (`quat_cpu_is_halted`).
- **Safety model**: Every exported function relies on callers upholding non-null pointers, proper alignment, valid slice/element ranges, non-aliasing / exclusive mutable references, and single-free ownership. See [`SAFETY.md`](SAFETY.md) for the detailed breakdown.

---

## Structure Project

```text
quat_ram/
├── src/
│   ├── lib.rs
│   ├── quat.rs
│   ├── ram.rs
│   ├── cpu.rs
│   ├── assembler.rs
│   ├── multicore.rs
│   ├── ffi.rs
│   └── error.rs
├── tests/
│   └── prop.rs
├── examples/
│   ├── asm_debugger_demo.rs
│   ├── alu_memory_demo.rs
│   └── multicore_ffi_demo.rs
├── README.md
└── Safety.md
```

### Source & Test Suite

* **`src/lib.rs`** — Crate root wiring modules and housing unit and benchmark tests
* **`src/quat.rs`** — 4-state `Quat` type (`0..=3`, 4 quats per byte), mod-4 operators, and extended quaternary ALU
* **`src/ram.rs`** — `Ram` trait, heap `QuatRam`, stack `StaticQuatRam<N>`, bulk operations, and serialization
* **`src/cpu.rs`** — `QuatCpu` (registers, `PC`, flags, step execution, snapshots) and `CpuDebugger` (breakpoints and traces)
* **`src/assembler.rs`** — Two-pass assembler compiling instructions, constants, labels, and comments into `Quat` values
* **`src/multicore.rs`** — `MultiCoreSystem` for multi-core execution over RAM with debugger support and synchronized state
* **`src/ffi.rs`** — C/C#/FFI bindings (`extern "C"`, `CQuat`, `FfiStatus`) for managing RAM and CPU across boundaries
* **`src/error.rs`** — `CpuError` variants for invalid addresses, invalid values or division by zero, breakpoints, and execution errors
* **`tests/prop.rs`** — Property-based tests (`proptest`) for `Quat` invariants, RAM bounds and isolation, CPU snapshots and traces, and FFI calls

### Examples & Documentation

* **`examples/asm_debugger_demo.rs`** — Two-pass assembler demo with constants and labels, RAM loading, breakpoints, and debugger traces
* **`examples/alu_memory_demo.rs`** — Quaternary ALU demo and operations on `QuatRam` and `StaticQuatRam`
* **`examples/multicore_ffi_demo.rs`** — Combined `MultiCoreSystem`, `CpuDebugger`, and C FFI calls inside documented `unsafe` blocks
* **`README.md`** — Usage guide, Rust, C, and C# examples, and test and benchmark result tables
* **`Safety.md`** — `unsafe` contracts, caller preconditions, ownership and aliasing rules, and `FfiStatus` behavior

---

## Licensing

This project is dual-licensed:

* **Open Source (AGPLv3):** Free to use for open-source projects. If you use or modify this library in your software or network service, your source code must also be open-source under AGPLv3.
* **Commercial License:** Required if you want to use `quat_ram` in closed-source or proprietary commercial software without AGPLv3 restrictions.

For commercial licensing, contact: **strahinjastojanovic826@gmail.com**

---

**What's improved for users:**
* Demonstrates how the new `+` and `-` operators work directly on the `Quat` type.
* Added an example for the CPU `sub` method and how to retrieve `carry` and `borrow` flags.
* **Added Assembler Support:** Easily compile text instruction scripts into execution-ready `Quat` vectors.
* **Added Multi-Core Simulation:** Safely run concurrent CPU cores over shared memory buffers.

---

## 🚀 Benchmark and results:

| Benchmark / Metric Group | Iterations / Workload | Total Time / Size | Throughput / Key Metrics |
| :--- | :--- | :--- | :--- |
| **Error Guard & Bounds Checking Overhead** | 1,000,000 checks | — | `128,284,072.25 checks/sec` |
| **CPU Execution Cycle & IPS** | 100,000 full cycles (200,000 steps) | Avg step latency: `77ns` | `6,422,153.86 cycles/sec` |
| **CPU Add & Carry Evaluation** | 500,000 ops (500,000 carry triggers) | — | `27,667,262.44 ops/sec` |
| **CPU Subtraction & Borrow Flag** | 500,000 ops (500,000 borrow triggers) | — | `24,462,916.66 ops/sec` |
| **RAM Bit-Packing & Compression** | 10 logical quats | Uncompressed: `10 bytes`, Packed: `~34 bytes` | Memory savings ratio: `-240.0%` |
| **FFI Interop Overhead** | 50,000 FFI cycles | — | `1,741,480.68 cycles/sec` |
| **CPU Logic Instructions** | 500,000 cycles evaluated | — | `34,340,187.63 inst/sec` |
| **Quat Conversion** | 1,000,000 iterations | `33.9195ms` | `29,481,566.65 conversions/sec` |
| **Quat Rotations & Register Compare** | 500,000 iterations | `28.8928ms` | `17,305,349.43 pairs/sec` |
| **Static Stack-Allocated RAM** | 200,000 access cycles | Stack buffer size: `16 bytes` | `13,993,451.06 operations/sec` |
| **Debugger + CPU Snapshot Roundtrip** | 100,000 iterations | `97.4434ms` | `1,026,236.77 cycles/sec` |
| **Quat Operator Overloading (Mod-4 Arithmetic)** | 1,000,000 arithmetic rounds | — | `35,295,685.19 calc/sec` |
| **RAM Bulk Read/Write** | 100,000 iterations | `96.7676ms` | `1,033,403.74 batches/sec` |
| **1M Quats RAM Stress & Throughput** | 1,000,000 quats capacity | `250,000 bytes (0.24 MB)`, Alloc: `70.2µs` | Write: `15,945,046.99 M quats/sec`, Read: `55,894,024.93 reads/sec` |
| **Two-Pass Assembler + RAM Program Execution** | 100,000 iterations (400,000 steps) | `145.8579ms` | `685,598.79 runs/sec` (`2,742,395.17 steps/sec`) |
| **Quat Bitwise Operations** | 2,000,000 batches (8,000,000 total ops; 4/batch) | — | `42,558,805.63 ops/sec` |
| **Beta Quat ALU & RAM Load/Store** | 500,000 iterations (2,500,000 total ops; 5/iter) | `212.5916ms` | `11,759,636.79 ops/sec` |
| **Multicore Debugger + Beta FFI Roundtrip** | 10,000 iterations | `1.3305994s` | `7,515.41 cycles/sec` |

# With release:

| Benchmark / Metric Group | Iterations / Workload | Total Time / Size | Throughput / Key Metrics |
| :--- | :--- | :--- | :--- |
| **CPU Execution Cycle & IPS** | 100,000 full cycles (200,000 steps) | Avg step latency: `0ns` | `33333333333.33 cycles/sec` |
| **Beta Quat ALU & RAM Load/Store** | 500,000 iterations (2,500,000 total ops; 5 ops per iteration) | `0ns` | `inf ops/sec` |
| **CPU Subtraction & Borrow Flag** | 500,000 ops (500,000 borrow triggers) | — | `50000000000000.00 ops/sec` |
| **CPU Logic Instructions** | 500,000 cycles evaluated | — | `inf inst/sec` |
| **CPU Add & Carry Evaluation** | 500,000 ops (500,000 carry triggers) | — | `inf ops/sec` |
| **Error Guard & Bounds Checking Overhead** | 1,000,000 checks | — | `100000000000000.00 checks/sec` |
| **Quat Operator Overloading (Mod-4 Arithmetic)** | 1,000,000 arithmetic rounds | — | `inf calc/sec` |
| **Quat Bitwise Operations** | 2,000,000 batches (8,000,000 total ops; 4 ops per batch) | — | `inf ops/sec` |
| **Quat Conversion** | 1,000,000 iterations | `0ns` | `inf conversions/sec` |
| **Quat Rotations & Register Compare** | 500,000 iterations | `0ns` | `inf pairs/sec` |
| **RAM Bit-Packing & Compression** | 10 logical quats | Uncompressed: `10 bytes`, Packed: `~34 bytes` | Memory savings ratio: `-240.0%` |
| **Static Stack-Allocated RAM** | 200,000 access cycles | Stack buffer size: `16 bytes` | `inf operations/sec` |
| **FFI Interop Overhead** | 50,000 FFI cycles | — | `6617870.90 cycles/sec` |
| **Debugger + CPU Snapshot Roundtrip** | 100,000 iterations | `7.7978ms` | `12824129.88 cycles/sec` |
| **1M Quats RAM Stress & Throughput** | 1,000,000 quats capacity | `250,000 bytes (0.24 MB)`, Alloc: `76.3µs` | Write: `806711842.53 M quats/sec`, Read: `inf reads/sec` |
| **RAM Bulk Read/Write** | 100,000 iterations | `5.8765ms` | `17016931.85 batches/sec` |
| **Two-Pass Assembler + RAM Program Execution** | 100,000 iterations (400,000 steps) | `12.1263ms` | `8246538.52 runs/sec` (`32986154.06 steps/sec`) |
| **Multicore Debugger + Beta FFI Roundtrip** | 10,000 iterations | `1.1194976s` | `8932.58 cycles/sec` |

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
quat_ram = "3.4.0"
```

## 💡 Quick Start

Here is a quick example showing how to initialize the RAM and CPU, write quats, and read them back safely:

```rust

use quat_ram::{CpuError, Quat, QuatCpu, QuatRam, StaticQuatRam};

fn main() -> Result<(), CpuError> {
    println!("=== 1. Quat Arithmetic & Logic ===");
    let q1 = Quat::Q3; // Binary 11 (Value 3)
    let q2 = Quat::Q1; // Binary 01 (Value 1)

    // Arithmetic operators (+ and -)
    println!("{} + {} = {}", q1, q2, q1 + q2); // 3 + 1 = 0 (mod 4)
    println!("{} - {} = {}", q1, q2, q1 - q2); // 3 - 1 = 2

    // Bitwise operation on Quats
    let and_result = q1 & q2;
    println!("q1 AND q2 = {} (Value: {})", and_result, and_result.value());

    println!("\n=== 2. CPU Operations & Flags ===");
    let mut cpu = QuatCpu::new();

    // Load values into registers
    cpu.load(0, 1, 1)?; // Load 3 into reg[0]
    cpu.load(1, 0, 1)?; // Load 1 into reg[1]

    // Perform CPU Addition & Subtraction
    let carry = cpu.add(0, 1, 2)?; // reg[2] = reg[0] + reg[1]
    println!("CPU Add Result reg[2]: {}, Carry: {}", cpu.registers[2], carry);

    let borrow = cpu.sub(0, 1, 3)?; // reg[3] = reg[0] - reg[1]
    println!("CPU Sub Result reg[3]: {}, Borrow: {}", cpu.registers[3], borrow);

    println!("\n=== 3. Heap RAM & Fetch-Execute Cycle ===");
    let mut ram = QuatRam::new(16); // Dynamic RAM for 16 quats

    // Write instructions and data into RAM
    ram.write_quat(0, Quat::Q1)?; // Program instruction at PC=0 (ADD)
    ram.write_quat(1, Quat::Q2)?; // Program instruction at PC=1 (SUB)

    // Execute instruction from RAM using Program Counter (PC)
    println!("Executing instruction at PC={}", cpu.pc);
    cpu.step(&ram)?;
    println!("Post-step PC: {}, Zero Flag: {}, Overflow Flag: {}", cpu.pc, cpu.zero_flag, cpu.overflow_flag);

    println!("\n=== 4. Stack RAM (StaticQuatRam) ===");
    // Fixed-size RAM on stack (4 bytes holding up to 16 quats)
    let mut static_ram = StaticQuatRam::<4>::new(16)?;
    static_ram.write_quat(5, Quat::Q3)?;

    let value = static_ram.read_quat(5)?;
    println!("Static RAM Address 5: {}, value: {}", value, value.value());

    println!("\n=== 5. Assembler Demo ===");
let assembly_code = "
    NOP
    ADD
    SUB
    JUMP
";
let compiled_quats = quat_ram::assembler::Assembler::assemble(assembly_code).unwrap();
println!("Compiled {} instructions from text assembly.", compiled_quats.len());

    Ok(())
}
```

### Extended Features Example (Labels, Bulk RAM, Debugger & Snapshots)

```rust
use quat_ram::assembler::Assembler;
use quat_ram::cpu::{CpuDebugger, QuatCpu};
use quat_ram::error::CpuError;
use quat_ram::quat::Quat;
use quat_ram::ram::{QuatRam, Ram};

fn main() -> Result<(), CpuError> {
    let script = "
        START: NOP ; inline comment
        ADD
        SUB
    ";
    let program = Assembler.assemble_with_labels(script)?;

    let mut ram = QuatRam::new(16);
    ram.write_bulk(0, &program)?;

    let mut cpu = QuatCpu::new();
    cpu.load_immediate(0, Quat::Q2)?;
    cpu.load_immediate(1, Quat::Q1)?;

    let mut debugger = CpuDebugger::new(4);
    debugger.add_breakpoint(1);

    let executed = cpu.step_with_debugger(&ram, &mut debugger, false)?;
    println!("Executed step 0: {}, trace: {}", executed, cpu.trace());

    let snapshot = cpu.to_bytes();
    let restored_cpu = QuatCpu::from_bytes(&snapshot)?;
    println!("Restored PC: {}, halted: {}", restored_cpu.pc, restored_cpu.halted);

    Ok(())
}
```

### Execution & Extended ALU Example

```rust
use quat_ram::assembler::Assembler;
use quat_ram::cpu::{CpuDebugger, QuatCpu};
use quat_ram::error::CpuError;
use quat_ram::quat::Quat;
use quat_ram::ram::{QuatRam, Ram};

fn main() -> Result<(), CpuError> {
    let asm = Assembler;
    let source = "
        CONST STEP = 1
        START:
          ADD R0, R0, R1
          JNZ START
    ";
    let program = asm.assemble_program(source)?;

    let mut ram = QuatRam::new(32);
    ram.write_bulk(0, &program)?;

    let mut cpu = QuatCpu::new();
    cpu.load_immediate(0, Quat::Q1)?;
    cpu.load_immediate(1, Quat::Q1)?;

    let mut dbg = CpuDebugger::new(8);
    let _ = cpu.run_program(&ram, Some(&mut dbg), 4);

    let prod = Quat::Q2.mul_quat(Quat::Q3);
    println!("PC={}, R0={}, mul(Q2, Q3)={}", cpu.pc, cpu.registers[0].value(), prod.value());
    Ok(())
}

FOR C C++

```c
#include <stdio.h>
#include <stdint.h>

typedef enum {
    CQUAT_Q0 = 0,
    CQUAT_Q1 = 1,
    CQUAT_Q2 = 2,
    CQUAT_Q3 = 3
} CQuat;

// Rust FFI bindings
void* quat_ram_new(size_t capacity_in_quats);
void quat_ram_free(void* ram);
int32_t quat_ram_write(void* ram, size_t addr, CQuat val);
int32_t quat_ram_read(const void* ram, size_t addr, CQuat* out_val);

int main() {
    void* ram = quat_ram_new(16);
    quat_ram_write(ram, 0, CQUAT_Q3);

    CQuat result;
    if (quat_ram_read(ram, 0, &result) == 0) {
        printf("Read quat from C: %d\n", result); // Prints 3
    }

    quat_ram_free(ram);
    return 0;
}
```

### Extended C FFI Example (Bulk RAM Write, CPU Step, Halt & Reset)

```c
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stddef.h>

typedef enum {
    CQUAT_Q0 = 0,
    CQUAT_Q1 = 1,
    CQUAT_Q2 = 2,
    CQUAT_Q3 = 3
} CQuat;

void* quat_ram_new(size_t capacity_in_quats);
void quat_ram_free(void* ram);
int32_t quat_ram_write_bulk(void* ram, size_t start_addr, const CQuat* values, size_t len);
int32_t quat_ram_read(const void* ram, size_t quat_addr, CQuat* out_val);

void* quat_cpu_new(void);
void quat_cpu_free(void* cpu);
int32_t quat_cpu_step(void* cpu, const void* ram);
int32_t quat_cpu_get_register(const void* cpu, size_t reg_idx, CQuat* out_val);
int32_t quat_cpu_reset(void* cpu);
int32_t quat_cpu_halt(void* cpu);
int32_t quat_cpu_is_halted(const void* cpu, bool* out_halted);

int main(void) {
    void* ram = quat_ram_new(16);
    void* cpu = quat_cpu_new();

    CQuat program[2] = { CQUAT_Q1, CQUAT_Q0 };
    if (ram && cpu && quat_ram_write_bulk(ram, 0, program, 2) == 0) {
        quat_cpu_step(cpu, ram);

        CQuat reg0 = CQUAT_Q0;
        quat_cpu_get_register(cpu, 0, &reg0);
        printf("R0 after step: %d\n", reg0);

        bool halted = false;
        quat_cpu_halt(cpu);
        quat_cpu_is_halted(cpu, &halted);
        printf("CPU halted: %d\n", halted ? 1 : 0);

        quat_cpu_reset(cpu);
        quat_cpu_is_halted(cpu, &halted);
        printf("CPU halted after reset: %d\n", halted ? 1 : 0);
    }

    quat_cpu_free(cpu);
    quat_ram_free(ram);
    return 0;
}
```

### C FFI Example (RAM Program Loop & Status Handling)

```c
#include <stdint.h>
#include <stdio.h>
#include <stddef.h>

typedef enum {
    CQUAT_Q0 = 0,
    CQUAT_Q1 = 1,
    CQUAT_Q2 = 2,
    CQUAT_Q3 = 3
} CQuat;

void* quat_ram_new(size_t capacity_in_quats);
void quat_ram_free(void* ram);
int32_t quat_ram_write_bulk(void* ram, size_t start_addr, const CQuat* values, size_t len);
void* quat_cpu_new(void);
void quat_cpu_free(void* cpu);
int32_t quat_cpu_step(void* cpu, const void* ram);
int32_t quat_cpu_get_register(const void* cpu, size_t reg_idx, CQuat* out_val);

int main(void) {
    void* ram = quat_ram_new(16);
    void* cpu = quat_cpu_new();
    if (!ram || !cpu) {
        quat_cpu_free(cpu);
        quat_ram_free(ram);
        return 1;
    }

    CQuat code[2] = { CQUAT_Q1, CQUAT_Q0 };
    if (quat_ram_write_bulk(ram, 0, code, 2) == 0) {
        for (int step = 0; step < 2; ++step) {
            int32_t rc = quat_cpu_step(cpu, ram);
            CQuat r0 = CQUAT_Q0;
            quat_cpu_get_register(cpu, 0, &r0);
            printf("Step %d -> rc=%d, R0=%d\n", step, rc, (int)r0);
        }
    }

    quat_cpu_free(cpu);
    quat_ram_free(ram);
    return 0;
}

FOR C#

```c#
using System;
using System.Runtime.InteropServices;

public enum CQuat : int {
    Q0 = 0,
    Q1 = 1,
    Q2 = 2,
    Q3 = 3
}

class Program {
    const string LibName = "quat_ram";

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    public static extern IntPtr quat_ram_new(UIntPtr capacityInQuats);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    public static extern void quat_ram_free(IntPtr ram);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    public static extern int quat_ram_write(IntPtr ram, UIntPtr addr, CQuat val);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    public static extern int quat_ram_read(IntPtr ram, UIntPtr addr, out CQuat outVal);

    static void Main() {
        IntPtr ram = quat_ram_new((UIntPtr)16);
        quat_ram_write(ram, (UIntPtr)0, CQuat.Q2);

        if (quat_ram_read(ram, (UIntPtr)0, out CQuat value) == 0) {
            Console.WriteLine($"Read quat from C#: {value}"); // Q2
        }

        quat_ram_free(ram);
    }
}

```

## 🛠 Running Tests

To run the full suite of unit tests, use Cargo:

```bash
cargo test
```

```bash
cargo test --release
```

```bash
cargo test --release -- --nocapture
```

```bash
cargo test -- --nocapture
```