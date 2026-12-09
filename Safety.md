# Safety Documentation (`quat_ram/src/ffi.rs`)

This document details the `unsafe` contracts, pointer/slice invariants, aliasing rules, and error handling across the FFI functions in `quat_ram/src/ffi.rs`, without repeating source code.

---

## Part 1: RAM FFI Functions

### 1. `quat_ram_new`

#### Caller Preconditions
- The caller owns the returned `*mut QuatRam` pointer, must ensure it is eventually freed at most once via `quat_ram_free` (never freed via an incompatible mechanism or freed twice), and must not dereference it concurrently with mutable aliases.

#### Inside `unsafe` & Ownership Behavior
- **Heap allocation & raw pointer export**: Allocates `QuatRam::new(capacity_in_quats)` on the heap inside a `Box` and returns `Box::into_raw(...)`, transferring ownership of the allocation to the caller.

### 2. `quat_ram_free`

#### Caller Preconditions
- When `ram` is non-null, it must have been allocated via `Box::into_raw` in `quat_ram_new`, must be freed **at most once**, must not be used afterward, and must have **no remaining aliases** when reclaimed.

#### Inside `unsafe` & Ownership Behavior
- **Null check & box drop**: Checks `if !ram.is_null()` and, inside `unsafe`, reconstructs and drops `Box::from_raw(ram)` to deallocate the `QuatRam` instance.

### 3. `quat_ram_write`

#### Caller Preconditions
- `ram` must be non-null, properly aligned, and point to a valid `QuatRam` instance with **no concurrent mutable or immutable aliases** for the duration of the call.

#### Inside `unsafe` & Ownership Behavior
- **Null check**: Returns `-1` if `ram` is null.
- **Exclusive mutable reference (`&mut *ram`)**: Inside `unsafe`, borrows `*ram` mutably under the caller's exclusive-access guarantee and calls `ram.write_quat(quat_addr, Quat::from(value))`, returning `0` on `Ok(_)` or `-1` on `Err(_)`.

### 4. `quat_ram_read`

#### Caller Preconditions
- `ram` must be non-null, properly aligned, and point to a valid `QuatRam` instance for the duration of the borrow (with no conflicting mutable aliases).
- `out_val` must be non-null, properly aligned, and valid for writing a `CQuat` value.

#### Inside `unsafe` & Ownership Behavior
- **Null check**: Returns `-1` if `ram` or `out_val` is null.
- **Shared reference (`&*ram`)**: Inside `unsafe`, borrows `*ram` immutably after null-checking `ram` and calls `ram.read_quat(quat_addr)`.
- **Writing output (`*out_val = CQuat::from(q)`)**: On `Ok(q)`, enters `unsafe` to write `CQuat::from(q)` into `*out_val` and returns `0`; on `Err(_)`, returns `-1`.

### 5. `quat_ram_write_bulk`

#### Caller Preconditions
- `ram` must be non-null and properly aligned for mutable access without conflicting aliases.
- When `len > 0`, `values` must be non-null, properly aligned, and point to `len` initialized `CQuat` elements valid for reads over the slice lifetime (and form a valid slice of `len` `CQuat` items).

#### Inside `unsafe` & Ownership Behavior
- **Null & empty-buffer guard**: Returns `FfiStatus::NullPointer as i32` if `ram.is_null() || (len > 0 && values.is_null())`.
- **Exclusive mutable reference & slice construction**: Inside `unsafe`, obtains `&mut *ram`; if `len == 0`, uses `&[]`, otherwise constructs `&[CQuat]` via `core::slice::from_raw_parts(values, len)` inside `unsafe`.
- **Conversion & bulk write**: Maps slice elements to `Quat` into a `Vec<Quat>`, calls `Ram::write_bulk(ram, start_addr, &quats)`, and returns `FfiStatus::Ok as i32` on `Ok(_)` or `FfiStatus::from(e) as i32` on `Err(e)`.

---

## Part 2: CPU FFI Functions

### 1. `quat_cpu_new`

#### Caller Preconditions
- The caller owns the returned `*mut QuatCpu` pointer, must ensure it is eventually freed at most once via `quat_cpu_free`, and must not dereference it concurrently with mutable aliases.

#### Inside `unsafe` & Ownership Behavior
- **Heap allocation & raw pointer export**: Allocates `QuatCpu::new()` on the heap inside a `Box` and returns `Box::into_raw(...)`, transferring ownership to the caller.

### 2. `quat_cpu_free`

#### Caller Preconditions
- When `cpu` is non-null, it must have been allocated via `Box::into_raw` in `quat_cpu_new`, must be freed **at most once**, and must have **no remaining aliases** when reclaimed.

#### Inside `unsafe` & Ownership Behavior
- **Null check & box drop**: Checks `if !cpu.is_null()` and, inside `unsafe`, reconstructs and drops `Box::from_raw(cpu)` to deallocate the `QuatCpu` instance.

### 3. `quat_cpu_step`

#### Caller Preconditions
- Both `cpu` and `ram` must be non-null, properly aligned, and point to valid instances, and must **not alias each other mutably** during `step` (with no conflicting aliases for the duration of the borrows).

#### Inside `unsafe` & Ownership Behavior
- **Null check**: Returns `-1` if `cpu` or `ram` is null.
- **Mutable CPU & shared RAM borrows**: Inside `unsafe`, obtains `&mut *cpu` and `&*ram`, calls `cpu.step(ram)`, and returns `0` on `Ok(_)` or `-1` on `Err(_)`.

### 4. `quat_cpu_get_register`

#### Caller Preconditions
- `cpu` must be non-null, properly aligned, and point to a valid `QuatCpu` instance for the duration of the borrow (with no conflicting mutable aliases).
- `out_val` must be non-null, properly aligned, and valid for writing a single `CQuat` value; `reg_idx` must satisfy `reg_idx < 4`.

#### Inside `unsafe` & Ownership Behavior
- **Null & bounds check**: Returns `-1` if `cpu.is_null() || out_val.is_null() || reg_idx >= 4`.
- **Shared reference & register write**: Inside `unsafe`, obtains `&*cpu`, and in a separate `unsafe` block writes `*out_val = CQuat::from(cpu.registers[reg_idx])` before returning `0`.

### 5. `quat_cpu_reset`

#### Caller Preconditions
- `cpu` must be non-null, properly aligned, and point to a valid `QuatCpu` instance that is **exclusively accessible** (no conflicting aliases) for the duration of the call.

#### Inside `unsafe` & Ownership Behavior
- **Null check**: Returns `FfiStatus::NullPointer as i32` if `cpu` is null.
- **Exclusive borrow & reset**: Inside `unsafe`, borrows `&mut *cpu` exclusively, calls `cpu.reset()`, and returns `FfiStatus::Ok as i32`.

### 6. `quat_cpu_halt`

#### Caller Preconditions
- `cpu` must be non-null, properly aligned, and point to a valid `QuatCpu` instance that is **exclusively accessible** (no conflicting aliases) for the duration of the call.

#### Inside `unsafe` & Ownership Behavior
- **Null check**: Returns `FfiStatus::NullPointer as i32` if `cpu` is null.
- **Exclusive borrow & halt**: Inside `unsafe`, borrows `&mut *cpu` exclusively, calls `cpu.halt()`, and returns `FfiStatus::Ok as i32`.

### 7. `quat_cpu_is_halted`

#### Caller Preconditions
- Both `cpu` and `out_halted` must be non-null, properly aligned, and valid for a single read (`*cpu`) and write (`*out_halted` as `bool`) respectively, with no conflicting mutable aliases.

#### Inside `unsafe` & Ownership Behavior
- **Null check**: Returns `FfiStatus::NullPointer as i32` if `cpu.is_null() || out_halted.is_null()`.
- **Shared reference & bool write**: Inside `unsafe`, borrows `&*cpu` to read `cpu.halted`, and inside `unsafe` writes `*out_halted = cpu.halted;` before returning `FfiStatus::Ok as i32`.


## Part 3: Additional / FFI Functions & Concurrency

### 1. New RAM / CPU / Debugger / Multicore FFI Entry Points
#### Caller Preconditions
- All pointers passed across the FFI boundary (`cpu`, `ram`, `debugger`, buffer pointers, and out-parameters) must be non-null (unless explicitly documented as optional/nullable for a zero-length slice) and properly aligned.
- Mutable pointers (`*mut QuatRam`, `*mut QuatCpu`, `*mut CpuDebugger`) must have **exclusive** access for the duration of the call, with no overlapping mutable or immutable aliases.
- Buffer lengths (`len`, `capacity`) must not overflow `usize` and must match valid allocated elements for reads/writes.

#### Inside `unsafe` & Ownership Behavior
- **Defensive null & status handling:** Returns the corresponding `FfiStatus` error code (`FfiStatus::NullPointer as i32` or bounds/invalid-value status) before dereferencing pointers or forming references.
- **Scoped borrows:** Converts raw pointers into `&T` or `&mut T` / slices only inside minimal `unsafe` scopes and drops those borrows before returning across `extern "C"`.

### 2. Multi-Core, Debugger & Snapshot Safety
- **No unsynchronized pointer sharing:** Do not share raw pointers to `QuatRam`, `QuatCpu`, or `CpuDebugger` across threads or callbacks without external synchronization.
- **Synchronized multi-core access:** In `MultiCoreSystem`, coordinate shared RAM and debugger access safely (e.g., via `Arc<Mutex<CpuDebugger>>`) so concurrent steps never race.
- **Snapshot validation:** Treat byte buffers passed to `from_bytes` as untrusted input and validate lengths/values safely rather than assuming valid layout.