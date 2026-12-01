use crate::instruction::{Instruction, InstructionError};

pub const MAX_INSTRUCTIONS: usize = 5;
const INSTRUCTION_BITS: usize = 11;
const INSTRUCTION_MASK: u64 = 0x7FF;
const PROGRAM_MASK: u64 = (1u64 << 55) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramError {
    InstructionIndexOutOfRange(usize),
    ProgramBitsOutOfRange(u64),
    InstructionEncodingFailed(InstructionError),
}

impl From<InstructionError> for ProgramError {
    fn from(err: InstructionError) -> Self {
        Self::InstructionEncodingFailed(err)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    bits: u64,
}

impl Program {
    pub fn new(instructions: [Instruction; MAX_INSTRUCTIONS]) -> Result<Self, ProgramError> {
        let bits = instructions.iter().enumerate().try_fold(0u64, |acc, (i, instr)| {
            Ok::<_, ProgramError>(acc | ((instr.encode()? as u64) << (INSTRUCTION_BITS * i)))
        })?;
        Ok(Self { bits })
    }

    pub fn from_bits(bits: u64) -> Result<Self, ProgramError> {
        if bits & !PROGRAM_MASK != 0 {
            return Err(ProgramError::ProgramBitsOutOfRange(bits));
        }
        Ok(Self { bits })
    }

    pub fn bits(&self) -> u64 {
        self.bits
    }

    pub fn instruction(&self, index: usize) -> Result<Instruction, ProgramError> {
        if index >= MAX_INSTRUCTIONS {
            return Err(ProgramError::InstructionIndexOutOfRange(index));
        }
        let encoded = ((self.bits >> (INSTRUCTION_BITS * index)) & INSTRUCTION_MASK) as u16;
        Ok(Instruction::decode(encoded)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::{Operation, Source};

    #[test]
    fn test_program_packing() {
        let instrs = [
            Instruction { operation: Operation::Add, destination: 0, a: Source::Input(0), b: Source::Input(1) },
            Instruction { operation: Operation::Sub, destination: 1, a: Source::Register(0), b: Source::Input(2) },
            Instruction { operation: Operation::Mul, destination: 2, a: Source::Register(1), b: Source::Register(2) },
            Instruction { operation: Operation::Max, destination: 3, a: Source::Input(3), b: Source::Register(0) },
            Instruction { operation: Operation::Min, destination: 0, a: Source::Register(3), b: Source::Input(1) },
        ];

        let prog = Program::new(instrs).unwrap();
        assert_eq!(Program::from_bits(prog.bits()).unwrap(), prog);

        for (i, expected) in instrs.iter().enumerate() {
            assert_eq!(prog.instruction(i).unwrap(), *expected);
        }

        assert_eq!(prog.instruction(5), Err(ProgramError::InstructionIndexOutOfRange(5)));
        assert_eq!(Program::from_bits(1u64 << 60), Err(ProgramError::ProgramBitsOutOfRange(1u64 << 60)));
    }
}
