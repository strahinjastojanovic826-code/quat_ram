use crate::quat::Quat;
use crate::error::CpuError;
use std::collections::HashMap;

pub struct Assembler;

impl Assembler {
    /// Parses a simple text assembly script into a sequence of Quats for RAM loading.
    pub fn assemble(source: &str) -> Result<Vec<Quat>, CpuError> {
        let mut quats = Vec::new();
        
        for line in source.lines() {
            let line = line.trim();
            // Skip empty lines and comments
            if line.is_empty() || line.starts_with(';') {
                continue;
            }

            let upper_line = line.to_uppercase();
            match upper_line.as_str() {
                "NOP" => quats.push(Quat::Q0),
                "ADD" => quats.push(Quat::Q1),
                "SUB" => quats.push(Quat::Q2),
                "JUMP" => quats.push(Quat::Q3),
                _ => return Err(CpuError::InvalidValue),
            }
        }

        Ok(quats)
    }
    fn strip_comment(line: &str) -> &str {
        match line.find(';') {
            Some(idx) => &line[..idx],
            None => line,
        }
    }

    /// Assembles lines with optional labels (`LABEL:`) and inline `;` comments.
    pub fn assemble_with_labels(&self, source: &str) -> Result<Vec<Quat>, CpuError> {
        let mut quats: Vec<Quat> = Vec::new();
        for raw_line in source.lines() {
            let code_part = Self::strip_comment(raw_line).trim();
            if code_part.is_empty() {
                continue;
            }
            let without_label = match code_part.split_once(':') {
                Some((_label, rest)) => rest.trim(),
                None => code_part,
            };
            if without_label.is_empty() {
                continue;
            }
            let mnemonic = without_label
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_uppercase();
            match mnemonic.as_str() {
                "NOP" => quats.push(Quat::Q0),
                "ADD" => quats.push(Quat::Q1),
                "SUB" => quats.push(Quat::Q2),
                "JUMP" | "JNZ" => quats.push(Quat::Q3),
                _ => return Err(CpuError::InvalidValue),
            }
        }
        Ok(quats)
    }

    fn parse_quat_operand(
        token: &str,
        constants: &HashMap<String, u8>,
    ) -> Result<Quat, CpuError> {
        let upper = token.trim().to_uppercase();
        if let Some(&c) = constants.get(&upper) {
            return Quat::try_from(c);
        }
        match upper.as_str() {
            "Q0" | "0" => Ok(Quat::Q0),
            "Q1" | "1" => Ok(Quat::Q1),
            "Q2" | "2" => Ok(Quat::Q2),
            "Q3" | "3" => Ok(Quat::Q3),
            _ => Err(CpuError::InvalidValue),
        }
    }

    fn parse_reg_index(token: &str) -> Result<usize, CpuError> {
        let upper = token.trim().to_uppercase();
        match upper.as_str() {
            "R0" => Ok(0),
            "R1" => Ok(1),
            "R2" => Ok(2),
            "R3" => Ok(3),
            _ => Err(CpuError::InvalidRegister),
        }
    }

    fn instruction_quat_len(mnemonic: &str) -> Result<usize, CpuError> {
        match mnemonic {
            "NOP" => Ok(1),
            "ADD" | "SUB" => Ok(4),
            "JNZ" => Ok(5),
            _ => Err(CpuError::InvalidInstruction),
        }
    }

    /// Two-pass assembler supporting `CONST <NAME> = <0..=3>`, `<LABEL>:` resolution,
    /// and strict syntax/range validation into packed `Quat` words.
    pub fn assemble_program(&self, source: &str) -> Result<Vec<Quat>, CpuError> {
        let mut constants: HashMap<String, u8> = HashMap::new();
        let mut labels: HashMap<String, usize> = HashMap::new();

        // Pass 1: collect constants and map labels to quaternary addresses.
        let mut pc: usize = 0;
        let mut normalized_lines: Vec<(usize, String)> = Vec::new();

        for raw_line in source.lines() {
            let code = Self::strip_comment(raw_line).trim();
            if code.is_empty() {
                continue;
            }

            let upper_start = code.to_uppercase();
            if upper_start.starts_with("CONST ") {
                let rest = code[6..].trim();
                let (name_raw, val_raw) = rest
                    .split_once('=')
                    .ok_or(CpuError::InvalidInstruction)?;
                let name = name_raw.trim().to_uppercase();
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    return Err(CpuError::InvalidInstruction);
                }
                let q = Self::parse_quat_operand(val_raw, &constants)?;
                constants.insert(name, q.value());
                continue;
            }

            let mut current = code;
            while let Some((label_part, after_colon)) = current.split_once(':') {
                let label = label_part.trim().to_uppercase();
                if label.is_empty()
                    || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    return Err(CpuError::InvalidInstruction);
                }
                if labels.contains_key(&label) {
                    return Err(CpuError::DuplicateLabel);
                }
                labels.insert(label, pc);
                current = after_colon.trim();
            }

            if current.is_empty() {
                continue;
            }

            let mnemonic = current
                .split_whitespace()
                .next()
                .ok_or(CpuError::InvalidInstruction)?
                .to_uppercase();
            let len = Self::instruction_quat_len(&mnemonic)?;
            normalized_lines.push((pc, current.to_string()));
            pc = pc.checked_add(len).ok_or(CpuError::InvalidAddress)?;
        }

        // Pass 2: emit quats and resolve label targets.
        let mut out: Vec<Quat> = Vec::with_capacity(pc);
        for (_addr, stmt) in normalized_lines {
            let mut parts = stmt.splitn(2, char::is_whitespace);
            let mnemonic = parts
                .next()
                .ok_or(CpuError::InvalidInstruction)?
                .to_uppercase();
            let args_str = parts.next().unwrap_or("").trim();

            match mnemonic.as_str() {
                "NOP" => {
                    if !args_str.is_empty() {
                        return Err(CpuError::InvalidInstruction);
                    }
                    out.push(Quat::Q0);
                }
                "ADD" | "SUB" => {
                    let args: Vec<&str> = args_str.split(',').collect();
                    if args.len() != 3 {
                        return Err(CpuError::InvalidInstruction);
                    }
                    let dest = Self::parse_reg_index(args[0])?;
                    let src1 = Self::parse_reg_index(args[1])?;
                    let src2 = Self::parse_reg_index(args[2])?;

                    let op_quat = if mnemonic == "ADD" {
                        Quat::Q1
                    } else {
                        Quat::Q2
                    };
                    out.push(op_quat);
                    out.push(Quat::from_u8_truncated(dest as u8));
                    out.push(Quat::from_u8_truncated(src1 as u8));
                    out.push(Quat::from_u8_truncated(src2 as u8));
                }
                "JNZ" => {
                    if args_str.is_empty() || args_str.contains(',') {
                        return Err(CpuError::InvalidInstruction);
                    }
                    let upper_target = args_str.to_uppercase();
                    let target_addr: usize = if let Some(&addr) = labels.get(&upper_target) {
                        addr
                    } else if let Ok(q) = Self::parse_quat_operand(args_str, &constants) {
                        q.value() as usize
                    } else if let Ok(num) = args_str.parse::<usize>() {
                        num
                    } else {
                        return Err(CpuError::UndefinedLabel);
                    };

                    if target_addr > 0xFF {
                        return Err(CpuError::InvalidAddress);
                    }

                    out.push(Quat::Q3);
                    for shift in [6, 4, 2, 0] {
                        let q_bits = ((target_addr >> shift) & 0b11) as u8;
                        out.push(Quat::from_u8_truncated(q_bits));
                    }
                }
                _ => return Err(CpuError::InvalidInstruction),
            }
        }

        Ok(out)
    }
    
}