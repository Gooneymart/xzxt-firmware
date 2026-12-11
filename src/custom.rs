//! Encoders and field definitions for the XZXT `custom-0` instruction set.
//!
//! These helpers return instruction words for test and binary emitters. They
//! reject reserved fields and invalid lanes instead of producing an encoding
//! the oracle treats as illegal.

pub const CUSTOM0_OPCODE: u32 = 0x0B;
pub const CSR_XZXT_FLAGS: u16 = 0x7C0;

/// Flag bit positions in CSR `0x7C0`.
pub mod flag {
    pub const CF: u8 = 0;
    pub const PF: u8 = 2;
    pub const AF: u8 = 4;
    pub const ZF: u8 = 6;
    pub const SF: u8 = 7;
    pub const OF: u8 = 11;
}

/// Operand width encoded in `funct7[1:0]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Width {
    W8 = 0,
    W16 = 1,
    W32 = 2,
    W64 = 3,
}

impl Width {
    const fn bits(self) -> u32 {
        (8u32 << (self as u32))
    }

    const fn lane_count(self) -> u8 {
        8 >> (self as u8)
    }
}

/// Condition IDs in `funct7[6:2]` for EVALCOND.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Condition {
    O = 0,
    NO = 1,
    B = 2,
    AE = 3,
    E = 4,
    NE = 5,
    BE = 6,
    A = 7,
    S = 8,
    NS = 9,
    P = 10,
    NP = 11,
    L = 12,
    GE = 13,
    LE = 14,
    GT = 15,
}

/// UPDFLAG operation IDs in `funct7[6:2]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FlagOp {
    Add = 0,
    Adc = 1,
    Sub = 2,
    Sbb = 3,
    And = 4,
    Or = 5,
    Xor = 6,
    Inc = 7,
    Dec = 8,
    Shl = 9,
    Shr = 10,
    Sar = 11,
    Rol = 12,
    Ror = 13,
}

const fn r_word(rd: u8, rs1: u8, rs2: u8, funct3: u8, funct7: u8) -> Option<u32> {
    if rd > 31 || rs1 > 31 || rs2 > 31 || funct3 > 7 || funct7 > 0x7f {
        return None;
    }
    Some(
        ((funct7 as u32) << 25)
            | ((rs2 as u32) << 20)
            | ((rs1 as u32) << 15)
            | ((funct3 as u32) << 12)
            | ((rd as u32) << 7)
            | CUSTOM0_OPCODE,
    )
}

/// Emit EVALCOND with its required zero source registers and reserved bits.
pub const fn evalcond(rd: u8, condition: Condition) -> Option<u32> {
    if rd == 0 || rd > 31 {
        return None;
    }
    r_word(rd, 0, 0, 0b001, (condition as u8) << 2)
}

/// Emit flags-only UPDFLAG. INC and DEC require the unused `rs2` to be zero.
pub const fn updflag(op: FlagOp, width: Width, rs1: u8, rs2: u8) -> Option<u32> {
    if rs1 > 31 || rs2 > 31 || (matches_unary(op) && rs2 != 0) {
        return None;
    }
    let funct7 = ((op as u8) << 2) | (width as u8);
    r_word(0, rs1, rs2, 0b000, funct7)
}

/// Emit SUBREG, zero-extending a selected lane to 64 bits.
pub const fn subreg(rd: u8, width: Width, rs1: u8, lane: u8) -> Option<u32> {
    if rd == 0 || rd > 31 || rs1 > 31 || lane >= width.lane_count() {
        return None;
    }
    let rs2 = lane;
    r_word(rd, rs1, rs2, 0b010, width as u8)
}

const fn matches_unary(op: FlagOp) -> bool {
    matches!(op, FlagOp::Inc | FlagOp::Dec)
}

/// Shift and rotate counts are interpreted as `(rs2 & 0x3f) % width_bits`.
/// A zero effective count preserves both the operand and the flags.
pub const fn effective_count(rs2: u64, width: Width) -> u32 {
    (rs2 as u32 & 0x3f) % width.bits()
}
