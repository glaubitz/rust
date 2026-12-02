use rustc_abi::Endian;

use crate::spec::{
    Arch, LinkSelfContainedDefault, StdCrate, StdSupport, Target, TargetMetadata, TargetOptions,
    base,
};

pub(crate) fn target() -> Target {
    let mut base = base::linux_gnu::opts();
    base.cpu = "sh4".into();
    base.max_atomic_width = Some(32);

    Target {
        llvm_target: "sh4-unknown-linux-gnu".into(),
        metadata: TargetMetadata {
            description: Some("SH4 Linux".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
            standard_library_support: StdSupport::from_crate(StdCrate::Std),
        },
        pointer_width: 32,
        data_layout: "e-m:e-p:32:32-i8:8-i16:16-i32:32-i64:64-f32:32-f64:64-a:0:32-n32-S32".into(),
        arch: Arch::SuperH,
        options: TargetOptions {
            endian: Endian::Little,
            mcount: "_mcount".into(),

            // LLD currently does not have support for SuperH
            link_self_contained: LinkSelfContainedDefault::False,
            ..base
        },
    }
}
