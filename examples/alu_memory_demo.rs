use quat_ram::error::CpuError;
use quat_ram::quat::Quat;
use quat_ram::ram::{QuatRam, Ram, StaticQuatRam};

fn main() {
    println!("=== [EXAMPLE 2: QUATERNARY ALU (BASE-4) + RAM LOAD/STORE] ===");

    let pairs = [
        (Quat::Q0, Quat::Q0),
        (Quat::Q1, Quat::Q2),
        (Quat::Q2, Quat::Q3),
        (Quat::Q3, Quat::Q3),
    ];

    for (a, b) in pairs {
        let add_mod4 = a + b;
        let sub_mod4 = a - b;
        let mul_mod4 = a.mul_quat(b);
        let nand_q = a.nand_quat(b);
        let nor_q = a.nor_quat(b);
        let xnor_q = a.xnor_quat(b);
        let min_q = a.min_quat(b);
        let max_q = a.max_quat(b);

        let div_str = match a.div_quat(b) {
            Ok(q) => q.value().to_string(),
            Err(CpuError::InvalidValue) => "ERR(DivByZero)".to_string(),
            Err(e) => format!("ERR({})", e),
        };
        let rem_str = match a.rem_quat(b) {
            Ok(q) => q.value().to_string(),
            Err(CpuError::InvalidValue) => "ERR(ModByZero)".to_string(),
            Err(e) => format!("ERR({})", e),
        };

        println!(
            "[ALU] a={}, b={} -> ADD={}, SUB={}, MUL={}, DIV={}, REM={}, NAND={}, NOR={}, XNOR={}, MIN={}, MAX={}",
            a.value(),
            b.value(),
            add_mod4.value(),
            sub_mod4.value(),
            mul_mod4.value(),
            div_str,
            rem_str,
            nand_q.value(),
            nor_q.value(),
            xnor_q.value(),
            min_q.value(),
            max_q.value()
        );
    }

    let mut dyn_ram = QuatRam::new(12);
    dyn_ram.memset(0, 12, Quat::Q1).expect("memset within capacity");
    dyn_ram.write_quat(3, Quat::Q3).expect("write at addr 3");
    dyn_ram.swap_quats(3, 7).expect("swap quats at 3 and 7");
    dyn_ram.copy_range(3, 8, 2).expect("copy range 3..5 to 8..10");

    let snapshot_dyn: Vec<u8> = dyn_ram
        .read_bulk(0, 12)
        .expect("read_bulk within capacity")
        .into_iter()
        .map(|q| q.value())
        .collect();
    println!(
        "[QuatRam] packed_bytes={}, quats[0..12]={:?}",
        dyn_ram.to_bytes().len(),
        snapshot_dyn
    );

    let mut stack_ram = StaticQuatRam::<4>::new(16).expect("16 quats fit in 4 bytes");
    stack_ram.memset(0, 16, Quat::Q0).expect("static memset ok");
    stack_ram.write_quat(0, Quat::Q2).expect("write addr 0");
    stack_ram.write_quat(15, Quat::Q3).expect("write addr 15");

    let packed_bytes = stack_ram.to_bytes();
    println!(
        "[StaticQuatRam<4>] stack_bytes={:?}, q[0]={}, q[15]={}",
        packed_bytes,
        stack_ram.read_quat(0).unwrap().value(),
        stack_ram.read_quat(15).unwrap().value()
    );
}