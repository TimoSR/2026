//importing the module: the calls keep the `public_internal::` prefix
use crate::abc::a_namespace_inside_abc::public_internal;

//importing the bare functions: the calls no longer show where they come from
use crate::abc::a_namespace_inside_abc::public_internal::{
    public_crate_internal_fn, public_internal_fn,
};

//lib.rs re-exports this function, so callers write `printer::hello_world()`
pub fn hello_world() {
    println!("Hello World!");
    public_internal::public_crate_internal_fn();
    public_internal::public_internal_fn();
    public_crate_internal_fn();
    public_internal_fn();
}
