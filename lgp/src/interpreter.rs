use crate::instruction::{Instruction, Operation, Source};
use crate::program::{MAX_INSTRUCTIONS, Program, ProgramError};

const EPSILON: f32 = 1.0e-6;
const MAX_VALUE: f32 = 1.0e6;

fn calculate(op: Operation, a: f32, b: f32) -> f32 {
    let res = match op {
        Operation::Add => a + b,
        Operation::Sub => a - b,
        Operation::Mul => a * b,
        Operation::Div => if b.abs() < EPSILON { 0.0 } else { a / b },
        Operation::Ln  => a.abs().max(EPSILON).ln(),
        Operation::Exp => a.clamp(-10.0, 10.0).exp(),
        Operation::Max => a.max(b),
        Operation::Min => a.min(b),
    };
    if res.is_finite() { res.clamp(-MAX_VALUE, MAX_VALUE) } else { 0.0 }
}

pub fn execute(program: &Program, inputs: [f32; 4]) -> Result<f32, ProgramError> {
    let mut regs = [0.0_f32; 4];
    let read = |src: Source, regs: &[f32; 4]| match src {
        Source::Input(i) => inputs[i as usize],
        Source::Register(i) => regs[i as usize],
    };

    for i in 0..MAX_INSTRUCTIONS {
        let Instruction { operation, destination, a, b } = program.instruction(i)?;
        regs[destination as usize] = calculate(operation, read(a, &regs), read(b, &regs));
    }

    Ok(regs[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execution_and_protections() {
        let nop = Instruction { operation: Operation::Add, destination: 3, a: Source::Input(0), b: Source::Input(0) };
        let prog = Program::new([
            Instruction { operation: Operation::Add, destination: 1, a: Source::Input(0), b: Source::Input(1) },
            Instruction { operation: Operation::Mul, destination: 0, a: Source::Register(1), b: Source::Input(2) },
            nop, nop, nop,
        ]).unwrap();

        assert_eq!(execute(&prog, [2.0, 3.0, 4.0, 0.0]).unwrap(), 20.0);
        assert_eq!(calculate(Operation::Div, 10.0, 0.0), 0.0);
        assert!(calculate(Operation::Ln, -1.0, 0.0).is_finite());
        assert_eq!(calculate(Operation::Exp, 1000.0, 0.0), MAX_VALUE);
    }
}
