//! X8A7 instruction encoding, draft version 0.1.

/// Every v0.1 instruction occupies one 32-bit word.
pub const INSTRUCTION_BYTES: u64 = 4;

/// Six-bit operation codes stored in bits 31..26.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    Nop = 0x00,
    Halt = 0x01,
    MovI = 0x02,
    Mov = 0x03,
    Add = 0x04,
    Sub = 0x05,
    And = 0x06,
    Or = 0x07,
    Xor = 0x08,
    LoadW = 0x09,
    StoreW = 0x0A,
    Jump = 0x0B,
    JumpZero = 0x0C,
    JumpNotZero = 0x0D,
    MovHi = 0x0E,
}

impl TryFrom<u8> for Opcode {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let opcode = match value {
            0x00 => Self::Nop,
            0x01 => Self::Halt,
            0x02 => Self::MovI,
            0x03 => Self::Mov,
            0x04 => Self::Add,
            0x05 => Self::Sub,
            0x06 => Self::And,
            0x07 => Self::Or,
            0x08 => Self::Xor,
            0x09 => Self::LoadW,
            0x0A => Self::StoreW,
            0x0B => Self::Jump,
            0x0C => Self::JumpZero,
            0x0D => Self::JumpNotZero,
            0x0E => Self::MovHi,
            other => return Err(other),
        };
        Ok(opcode)
    }
}

/// Encode a register-register-register instruction such as ADD or SUB.
#[must_use]
pub const fn encode_rrr(opcode: Opcode, destination: u8, left: u8, right: u8) -> u32 {
    ((opcode as u32) << 26)
        | (((destination as u32) & 0x1F) << 21)
        | (((left as u32) & 0x1F) << 16)
        | (((right as u32) & 0x1F) << 11)
}

/// Encode MOVI with a signed 21-bit immediate.
#[must_use]
pub const fn encode_i21(opcode: Opcode, destination: u8, immediate: i32) -> u32 {
    ((opcode as u32) << 26)
        | (((destination as u32) & 0x1F) << 21)
        | ((immediate as u32) & 0x001F_FFFF)
}

/// Encode a native-word memory operation. The offset is a signed byte offset.
#[must_use]
pub const fn encode_memory(opcode: Opcode, register: u8, base: u8, offset: i16) -> u32 {
    ((opcode as u32) << 26)
        | (((register as u32) & 0x1F) << 21)
        | (((base as u32) & 0x1F) << 16)
        | (offset as u16 as u32)
}

/// Encode an unconditional PC-relative jump with a signed 26-bit byte offset.
#[must_use]
pub const fn encode_jump(byte_offset: i32) -> u32 {
    ((Opcode::Jump as u32) << 26) | ((byte_offset as u32) & 0x03FF_FFFF)
}

/// Encode JUMP-ZERO or JUMP-NOT-ZERO with a signed 16-bit byte offset.
#[must_use]
pub const fn encode_conditional_branch(opcode: Opcode, register: u8, byte_offset: i16) -> u32 {
    ((opcode as u32) << 26) | (((register as u32) & 0x1F) << 21) | (byte_offset as u16 as u32)
}

/// Encode the no-operation instruction.
#[must_use]
pub const fn encode_nop() -> u32 {
    (Opcode::Nop as u32) << 26
}

/// Encode the halt instruction.
#[must_use]
pub const fn encode_halt() -> u32 {
    (Opcode::Halt as u32) << 26
}
