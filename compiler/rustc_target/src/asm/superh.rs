use std::fmt;

use rustc_span::{Symbol, sym};

use super::{InlineAsmArch, InlineAsmType, ModifierInfo};

def_reg_class! {
    SuperH SuperHInlineAsmRegClass {
        reg,
        freg,
        dreg,
    }
}

impl SuperHInlineAsmRegClass {
    pub fn valid_modifiers(self, _arch: super::InlineAsmArch) -> &'static [char] {
        &[]
    }

    pub fn suggest_class(self, _arch: InlineAsmArch, _ty: InlineAsmType) -> Option<Self> {
        None
    }

    pub fn suggest_modifier(
        self,
        _arch: InlineAsmArch,
        _ty: InlineAsmType,
    ) -> Option<ModifierInfo> {
        None
    }

    pub fn default_modifier(self, _arch: InlineAsmArch) -> Option<ModifierInfo> {
        None
    }

    pub fn supported_types(
        self,
        _arch: InlineAsmArch,
    ) -> &'static [(InlineAsmType, Option<Symbol>)] {
        match self {
            Self::reg => types! { _: I8, I16, I32; },
            Self::freg => types! { fp32: F32; },
            Self::dreg => types! { fp64: F64; },
        }
    }
}

fn has_fp32(
    _arch: InlineAsmArch,
    _reloc_model: crate::spec::RelocModel,
    target_features: &rustc_data_structures::fx::FxIndexSet<Symbol>,
    _target: &crate::spec::Target,
    _is_clobber: bool,
) -> Result<(), &'static str> {
    if target_features.contains(&sym::fp32) {
        Ok(())
    } else {
        Err("register class `freg` requires the `fp32` target feature")
    }
}

fn has_fp64(
    _arch: InlineAsmArch,
    _reloc_model: crate::spec::RelocModel,
    target_features: &rustc_data_structures::fx::FxIndexSet<Symbol>,
    _target: &crate::spec::Target,
    _is_clobber: bool,
) -> Result<(), &'static str> {
    if target_features.contains(&sym::fp64) {
        Ok(())
    } else {
        Err("register class `dreg` requires the `fp64` target feature")
    }
}

def_regs! {
    SuperH SuperHInlineAsmReg SuperHInlineAsmRegClass {
        r0: reg = ["r0"],
        r1: reg = ["r1"],
        r2: reg = ["r2"],
        r3: reg = ["r3"],
        r4: reg = ["r4"],
        r5: reg = ["r5"],
        r6: reg = ["r6"],
        r7: reg = ["r7"],
        r8: reg = ["r8"],
        r9: reg = ["r9"],
        r10: reg = ["r10"],
        r11: reg = ["r11"],
        r12: reg = ["r12"],
        r13: reg = ["r13"],
        fr0: freg = ["fr0"] % has_fp32,
        fr1: freg = ["fr1"] % has_fp32,
        fr2: freg = ["fr2"] % has_fp32,
        fr3: freg = ["fr3"] % has_fp32,
        fr4: freg = ["fr4"] % has_fp32,
        fr5: freg = ["fr5"] % has_fp32,
        fr6: freg = ["fr6"] % has_fp32,
        fr7: freg = ["fr7"] % has_fp32,
        fr8: freg = ["fr8"] % has_fp32,
        fr9: freg = ["fr9"] % has_fp32,
        fr10: freg = ["fr10"] % has_fp32,
        fr11: freg = ["fr11"] % has_fp32,
        fr12: freg = ["fr12"] % has_fp32,
        fr13: freg = ["fr13"] % has_fp32,
        fr14: freg = ["fr14"] % has_fp32,
        fr15: freg = ["fr15"] % has_fp32,
        dr0: dreg = ["dr0"] % has_fp64,
        dr2: dreg = ["dr2"] % has_fp64,
        dr4: dreg = ["dr4"] % has_fp64,
        dr6: dreg = ["dr6"] % has_fp64,
        dr8: dreg = ["dr8"] % has_fp64,
        dr10: dreg = ["dr10"] % has_fp64,
        dr12: dreg = ["dr12"] % has_fp64,
        dr14: dreg = ["dr14"] % has_fp64,
        #error = ["r14", "fp"] =>
            "r14 (frame pointer) is reserved by LLVM and cannot be used as an operand for inline asm",
        #error = ["r15", "sp"] =>
            "the stack pointer cannot be used as an operand for inline asm",
        #error = ["pc"] =>
            "the program counter cannot be used as an operand for inline asm",
        #error = ["pr"] =>
            "the procedure register cannot be used as an operand for inline asm",
        #error = ["gbr"] =>
            "the global base register cannot be used as an operand for inline asm",
        #error = ["vbr"] =>
            "the vector base register cannot be used as an operand for inline asm",
        #error = ["sr"] =>
            "the status register cannot be used as an operand for inline asm",
        #error = ["mach", "macl"] =>
            "multiply-accumulate registers cannot be used as an operand for inline asm",
    }
}

impl SuperHInlineAsmReg {
    pub fn emit(
        self,
        out: &mut dyn fmt::Write,
        _arch: InlineAsmArch,
        _modifier: Option<char>,
    ) -> fmt::Result {
        out.write_str(self.name())
    }
}
