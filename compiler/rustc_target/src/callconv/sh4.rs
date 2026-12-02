use rustc_abi::{CanonAbi, Reg, Size, TyAbiInterface, Uniform};

use crate::callconv::{ArgAbi, ComputeCallConv};

fn classify_ret<Ty>(ret: &mut ArgAbi<'_, Ty>) {
    if !ret.layout.is_sized() {
        // Not touching this...
        return;
    }
    if ret.layout.is_aggregate() {
        let size = ret.layout.size;
        let bits = size.bits();
        // SH-4 ABI returns aggregates up to 64 bits in r0 / r1,
        // and larger aggregates via hidden pointer (sret in r2).
        if bits == 0 {
            ret.make_indirect();
        } else if bits <= 32 {
            ret.cast_to(Reg::i32());
        } else if bits <= 64 {
            ret.cast_to(Uniform::new(Reg::i32(), Size::from_bytes(8)));
        } else {
            ret.make_indirect();
        }
    } else {
        ret.extend_integer_width_to(32);
    }
}

fn classify_arg<'a, Ty, C>(cx: &C, arg: &mut ArgAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    if !arg.layout.is_sized() {
        // Not touching this...
        return;
    }
    if arg.layout.pass_indirectly_in_non_rustic_abis(cx) {
        arg.make_indirect();
        return;
    }
    if arg.layout.is_aggregate() {
        let size = arg.layout.size;
        if size.bits() == 0 {
            arg.ignore();
        } else {
            // SH-4 passes aggregates in general-purpose registers (r4..r7)
            // and spills the remainder onto the stack as 32-bit words.
            arg.cast_to(Uniform::new(Reg::i32(), size.align_to(Size::from_bytes(4))));
        }
    } else {
        arg.extend_integer_width_to(32);
    }
}

pub(crate) struct Sh4CallConv;

impl<'a, Ty, C> ComputeCallConv<'a, Ty, C> for Sh4CallConv
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    fn new(_cx: &C, _conv: CanonAbi, _c_variadic: bool) -> Self {
        Self
    }

    fn compute_ret_abi(&mut self, _cx: &C, ret: &mut ArgAbi<'a, Ty>) {
        classify_ret(ret);
    }

    fn compute_arg_abi(&mut self, cx: &C, arg: &mut ArgAbi<'a, Ty>, _is_vararg: bool) {
        classify_arg(cx, arg);
    }
}
