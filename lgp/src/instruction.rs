// les 8 opérations possibles, ça rentre pile sur 3 bits
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Sub,
    Mul,
    Div,
    Ln,
    Exp,
    Max,
    Min,
}

impl Operation {
    fn encode(self) -> u16 {
        match self {
            Self::Add => 0b000,
            Self::Sub => 0b001,
            Self::Mul => 0b010,
            Self::Div => 0b011,
            Self::Ln => 0b100,
            Self::Exp => 0b101,
            Self::Max => 0b110,
            Self::Min => 0b111,
        }
    }

    fn decode(bits: u16) -> Self {
        match bits {
            0b000 => Self::Add,
            0b001 => Self::Sub,
            0b010 => Self::Mul,
            0b011 => Self::Div,
            0b100 => Self::Ln,
            0b101 => Self::Exp,
            0b110 => Self::Max,
            0b111 => Self::Min,
            _ => unreachable!(), // on masque avec 0b111 avant d'appeler, donc impossible
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Input(u8),
    Register(u8),
}

impl Source {
    // 3 bits : le premier dit si c'est une entrée (0) ou un registre (1),
    // les deux autres donnent le numéro
    fn encode(self) -> Result<u16, InstructionError> {
        match self {
            Self::Input(i) if i < 4 => Ok(i as u16),
            Self::Register(i) if i < 4 => Ok(0b100 | i as u16),
            Self::Input(i) | Self::Register(i) => Err(InstructionError::InvalidOperandIndex(i)),
        }
    }

    fn decode(bits: u16) -> Self {
        let idx = (bits & 0b011) as u8;
        if bits & 0b100 == 0 {
            Self::Input(idx)
        } else {
            Self::Register(idx)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionError {
    InvalidDestination(u8),
    InvalidOperandIndex(u8),
    EncodedValueTooLarge(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub operation: Operation,
    pub destination: u8, // numéro du registre où va le résultat
    pub a: Source,
    pub b: Source,
}

impl Instruction {
    // Format sur 11 bits : [op: 3][dest: 2][a: 3][b: 3]
    pub fn encode(self) -> Result<u16, InstructionError> {
        if self.destination >= 4 {
            return Err(InstructionError::InvalidDestination(self.destination));
        }
        // on décale chaque champ à sa place puis on assemble avec des OU
        Ok((self.operation.encode() << 8)
            | ((self.destination as u16) << 6)
            | (self.a.encode()? << 3)
            | self.b.encode()?)
    }

    pub fn decode(bits: u16) -> Result<Self, InstructionError> {
        // 0x7FF = les 11 bits à 1
        if bits > 0x7FF {
            return Err(InstructionError::EncodedValueTooLarge(bits));
        }
        Ok(Self {
            operation: Operation::decode((bits >> 8) & 0b111),
            destination: ((bits >> 6) & 0b11) as u8,
            a: Source::decode((bits >> 3) & 0b111),
            b: Source::decode(bits & 0b111),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_decode_and_errors() {
        let instr = Instruction {
            operation: Operation::Max,
            destination: 0,
            a: Source::Input(1),
            b: Source::Register(2),
        };
        let encoded = instr.encode().unwrap();
        assert_eq!(encoded, 0b110_0000_1110); // 110 | 00 | 001 | 110
        assert_eq!(Instruction::decode(encoded).unwrap(), instr);

        // les cas qui doivent planter
        assert_eq!(
            Instruction {
                destination: 4,
                ..instr
            }
            .encode(),
            Err(InstructionError::InvalidDestination(4))
        );
        assert_eq!(
            Instruction {
                a: Source::Input(4),
                ..instr
            }
            .encode(),
            Err(InstructionError::InvalidOperandIndex(4))
        );
        assert_eq!(
            Instruction::decode(0x800),
            Err(InstructionError::EncodedValueTooLarge(0x800))
        );
    }
}
