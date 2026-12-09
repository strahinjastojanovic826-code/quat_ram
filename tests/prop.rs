use proptest::prelude::*;
use quat_ram::cpu::{CpuDebugger, QuatCpu};
use quat_ram::error::CpuError;
use quat_ram::ffi::{
    quat_ram_free, quat_ram_new, quat_ram_read, quat_ram_write, CQuat, FfiStatus,
};
use quat_ram::quat::Quat;
use quat_ram::ram::{QuatRam, Ram, StaticQuatRam};

fn quat_strategy() -> impl Strategy<Value = Quat> {
    (0u8..=3u8).prop_map(|v| Quat::try_from(v).expect("0..=3 is always a valid Quat"))
}

fn cquat_strategy() -> impl Strategy<Value = CQuat> {
    quat_strategy().prop_map(CQuat::from)
}

proptest! {
    #[test]
    fn prop_quat_roundtrip_and_mod4_bounds(
        a in quat_strategy(),
        b in quat_strategy(),
        shift in 0u32..16u32
    ) {
        let (b1, b0) = a.to_bits();
        let rebuilt = Quat::from_bits(b1, b0).expect("valid bits should produce Quat");
        prop_assert_eq!(rebuilt, a);
        prop_assert!(a.value() <= 3);

        let sum = a + b;
        let diff = a - b;
        let prod = a.mul_quat(b);
        prop_assert!(sum.value() <= 3);
        prop_assert!(diff.value() <= 3);
        prop_assert!(prod.value() <= 3);

        let rot_twice = a.rotl_quat(shift + 2);
        let rot_base = a.rotl_quat(shift);
        prop_assert_eq!(rot_twice, rot_base);
    }

    #[test]
    fn prop_quat_div_and_rem_never_panic(a in quat_strategy(), b in quat_strategy()) {
        if b == Quat::Q0 {
            prop_assert_eq!(a.div_quat(b), Err(CpuError::InvalidValue));
            prop_assert_eq!(a.rem_quat(b), Err(CpuError::InvalidValue));
        } else {
            let q = a.div_quat(b).expect("non-zero divisor should succeed");
            let r = a.rem_quat(b).expect("non-zero divisor should succeed");
            prop_assert!(q.value() <= 3);
            prop_assert!(r.value() <= 3);
            prop_assert_eq!(q.value() * b.value() + r.value(), a.value());
        }
    }

    #[test]
    fn prop_ram_neighbor_isolation_and_serialization(
        cap in 4usize..=64usize,
        addr in 0usize..64usize,
        val in quat_strategy()
    ) {
        let target_addr = addr % cap;
        let mut ram = QuatRam::new(cap);

        for i in 0..cap {
            ram.write_quat(i, Quat::Q1).expect("address within capacity");
        }

        ram.write_quat(target_addr, val).expect("target address within capacity");
        prop_assert_eq!(ram.read_quat(target_addr).unwrap(), val);

        for i in 0..cap {
            if i != target_addr {
                prop_assert_eq!(ram.read_quat(i).unwrap(), Quat::Q1);
            }
        }

        let bytes = ram.to_bytes();
        let restored = QuatRam::from_bytes(cap, &bytes).expect("valid serialized bytes");
        for i in 0..cap {
            prop_assert_eq!(restored.read_quat(i).unwrap(), ram.read_quat(i).unwrap());
        }
    }

    #[test]
    fn prop_static_ram_bounds_and_bulk_roundtrip(
        q0 in quat_strategy(),
        q1 in quat_strategy(),
        q2 in quat_strategy(),
        q3 in quat_strategy()
    ) {
        let mut sram = StaticQuatRam::<4>::new(16).expect("16 quats fit in 4 packed bytes");
        let payload = [q0, q1, q2, q3];
        sram.write_bulk(0, &payload).expect("bulk write within capacity");
        let read_back = sram.read_bulk(0, 4).expect("bulk read within capacity");
        prop_assert_eq!(read_back, payload.to_vec());
        prop_assert_eq!(sram.read_quat(16), Err(CpuError::InvalidAddress));
    }

    #[test]
    fn prop_cpu_snapshot_roundtrip_and_debugger_trace(
        r0 in quat_strategy(),
        r1 in quat_strategy(),
        pc_steps in 0usize..8usize
    ) {
        let mut cpu = QuatCpu::new();
        cpu.load_immediate(0, r0).unwrap();
        cpu.load_immediate(1, r1).unwrap();
        let _ = cpu.add(0, 1, 2).unwrap();

        let mut dbg = CpuDebugger::new(16);
        let mut ram = QuatRam::new(32);
        for addr in 0..32 {
            ram.write_quat(addr, Quat::Q0).unwrap();
        }

        for _ in 0..pc_steps {
            let _ = cpu.step_with_debugger(&ram, &mut dbg, false).unwrap();
        }

        let snap = cpu.to_bytes();
        let restored = QuatCpu::from_bytes(&snap).unwrap();
        prop_assert_eq!(restored.registers, cpu.registers);
        prop_assert_eq!(restored.pc, cpu.pc);
        prop_assert_eq!(restored.zero_flag, cpu.zero_flag);
        prop_assert_eq!(restored.overflow_flag, cpu.overflow_flag);
        prop_assert_eq!(restored.halted, cpu.halted);
        prop_assert_eq!(dbg.history.len(), pc_steps);
    }

    #[test]
    fn prop_ffi_ram_write_read_roundtrip(addr in 0usize..16usize, val in cquat_strategy()) {
        // SAFETY: `quat_ram_new(16)` returns a valid heap-allocated `QuatRam` pointer.
        // We check for null, pass valid aligned pointers without concurrent aliases to
        // `quat_ram_write` and `quat_ram_read`, and free the allocation once via `quat_ram_free`.
        unsafe {
            let ram_ptr = quat_ram_new(16);
            prop_assert!(!ram_ptr.is_null());

            let write_status = quat_ram_write(ram_ptr, addr, val);
            prop_assert_eq!(write_status, FfiStatus::Ok as i32);

            let mut out_val = CQuat::Q0;
            let read_status = quat_ram_read(ram_ptr, addr, &mut out_val);
            prop_assert_eq!(read_status, FfiStatus::Ok as i32);
            prop_assert_eq!(out_val, val);

            quat_ram_free(ram_ptr);
        }
    }
}