use crate::instruction::{Instruction, InstructionError};

pub const MAX_INSTRUCTIONS: usize = 5;
const INSTRUCTION_BITS: usize = 11;
const INSTRUCTION_MASK: u64 = 0x7FF; // 11 bits à 1
const PROGRAM_MASK: u64 = (1u64 << 55) - 1; // 55 = 5 instructions x 11 bits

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

// tout le programme tient dans un seul u64
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    bits: u64,
}

impl Program {
    pub fn new(instructions: [Instruction; MAX_INSTRUCTIONS]) -> Result<Self, ProgramError> {
        // l'instruction i est décalée de 11*i bits, donc la première est tout en bas
        // try_fold s'arrête dès qu'un encode échoue
        let bits = instructions
            .iter()
            .enumerate()
            .try_fold(0u64, |acc, (i, instr)| {
                Ok::<_, ProgramError>(acc | ((instr.encode()? as u64) << (INSTRUCTION_BITS * i)))
            })?;
        Ok(Self { bits })
    }

    pub fn from_bits(bits: u64) -> Result<Self, ProgramError> {
        // refuse tout ce qui dépasse le 55e bit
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
        // opération inverse de new : on redescend puis on garde 11 bits
        let encoded = ((self.bits >> (INSTRUCTION_BITS * index)) & INSTRUCTION_MASK) as u16;
        Ok(Instruction::decode(encoded)?)
    }

    // Sauvegarde du programme dans un fichier texte
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        std::fs::write(path, self.bits().to_string())
    }

    // Chargement du programme depuis un fichier texte
    pub fn load(path: &str) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;

        // Conversion du texte en u64
        let bits = content.trim().parse::<u64>().map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Format de fichier invalide",
            )
        })?;

        // Vérification des 55 bits du programme
        Self::from_bits(bits)
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "Programme invalide"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::{Operation, Source};

    #[test]
    fn test_program_packing() {
        // 5 instructions différentes pour voir si elles ne se mélangent pas
        let instrs = [
            Instruction {
                operation: Operation::Add,
                destination: 0,
                a: Source::Input(0),
                b: Source::Input(1),
            },
            Instruction {
                operation: Operation::Sub,
                destination: 1,
                a: Source::Register(0),
                b: Source::Input(2),
            },
            Instruction {
                operation: Operation::Mul,
                destination: 2,
                a: Source::Register(1),
                b: Source::Register(2),
            },
            Instruction {
                operation: Operation::Max,
                destination: 3,
                a: Source::Input(3),
                b: Source::Register(0),
            },
            Instruction {
                operation: Operation::Min,
                destination: 0,
                a: Source::Register(3),
                b: Source::Input(1),
            },
        ];

        let prog = Program::new(instrs).unwrap();
        assert_eq!(Program::from_bits(prog.bits()).unwrap(), prog);

        for (i, expected) in instrs.iter().enumerate() {
            assert_eq!(prog.instruction(i).unwrap(), *expected);
        }

        assert_eq!(
            prog.instruction(5),
            Err(ProgramError::InstructionIndexOutOfRange(5))
        );
        assert_eq!(
            Program::from_bits(1u64 << 60),
            Err(ProgramError::ProgramBitsOutOfRange(1u64 << 60))
        );
    }
    #[test]
    fn test_save_and_load() {
        // Création d'un programme
        let program = Program::from_bits(353800430278675).unwrap();

        // Création d'un fichier temporaire
        let path = std::env::temp_dir().join(format!("prog64_test_{}.txt", std::process::id()));
        let filename = path.to_str().unwrap();

        // Sauvegarde du programme
        program.save(filename).unwrap();

        // Chargement du programme
        let loaded = Program::load(filename).unwrap();

        // Vérification de l'égalité des deux programmes
        assert_eq!(program, loaded);

        // Suppression du fichier temporaire
        std::fs::remove_file(filename).unwrap();
    }
}
