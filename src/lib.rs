//! Community native modules (`nshm`) for NSH.
//!
//! Each module is an opt-in Cargo feature (`default = []`) registered under the
//! `"v42-nshm"` import specifier.

#[cfg(feature = "pixel-fit")]
pub mod pixel_fit;
#[cfg(feature = "reduce-transparency")]
pub mod reduce_transparency;

use nsh_core::prelude::*;

/// Registers the enabled `v42-nshm` modules under `"v42-nshm"`.
#[native_module("v42-nshm")]
fn native(registry: &mut Registry) {
    #[cfg(feature = "reduce-transparency")]
    registry
        .module::<reduce_transparency::ReduceTransparency>()
        .provides("v42-reduce-transparency");
    #[cfg(feature = "pixel-fit")]
    pixel_fit::register(registry);
    let _ = registry;
}
