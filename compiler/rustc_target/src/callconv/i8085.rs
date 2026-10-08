// Intel 8085 calling convention.
//
// Scalars are direct. Aggregate results use an sret pointer; aggregate
// arguments occupy inline stack storage (LLVM byval), matching Clang.

use crate::callconv::{ArgAbi, FnAbi};

fn classify_ret_ty<Ty>(ret: &mut ArgAbi<'_, Ty>) {
    if ret.layout.is_aggregate() {
        ret.make_indirect();
    }
}

fn classify_arg_ty<Ty>(arg: &mut ArgAbi<'_, Ty>) {
    if arg.layout.is_aggregate() {
        arg.pass_by_stack_offset(None);
    }
}

pub(crate) fn compute_abi_info<Ty>(fty: &mut FnAbi<'_, Ty>) {
    if !fty.ret.is_ignore() {
        classify_ret_ty(&mut fty.ret);
    }

    for arg in fty.args.iter_mut() {
        if arg.is_ignore() {
            continue;
        }

        classify_arg_ty(arg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::callconv::{ArgAttributes, PassMode};
    use rustc_abi::{
        AbiAndPrefAlign, Align, BackendRepr, FieldsShape, Layout, LayoutData, Size,
        TyAndLayout, Variants, FIRST_VARIANT,
    };
    use rustc_data_structures::intern::Interned;

    fn aggregate(size: u64) -> ArgAbi<'static, ()> {
        let align = Align::from_bytes(1).unwrap();
        let data = Box::leak(Box::new(LayoutData {
            fields: FieldsShape::Array { stride: Size::from_bytes(1), count: size },
            variants: Variants::Single { index: FIRST_VARIANT },
            backend_repr: BackendRepr::Memory { sized: true },
            largest_niche: None,
            uninhabited: false,
            align: AbiAndPrefAlign::new(align),
            size: Size::from_bytes(size),
            max_repr_align: None,
            unadjusted_abi_align: align,
            randomization_seed: Default::default(),
        }));
        ArgAbi {
            layout: TyAndLayout { ty: (), layout: Layout(Interned::new_unchecked(data)) },
            mode: PassMode::Direct(ArgAttributes::new()),
        }
    }

    #[test]
    fn aggregate_arguments_are_inline_byval() {
        for size in [1, 3, 6, 9, 16] {
            let mut arg = aggregate(size);
            classify_arg_ty(&mut arg);
            assert!(matches!(arg.mode, PassMode::Indirect { on_stack: true, .. }));
        }
    }

    #[test]
    fn aggregate_results_remain_sret() {
        for size in [1, 3, 6, 9, 16] {
            let mut ret = aggregate(size);
            classify_ret_ty(&mut ret);
            assert!(matches!(ret.mode, PassMode::Indirect { on_stack: false, .. }));
        }
    }
}
