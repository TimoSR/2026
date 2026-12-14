//the long way: the full path from the crate root, one import per function
//it works, but `crate::abc::` is not needed: `a_namespace_inside_abc` is defined
//in this same file, so it is already in scope
//importing the bare function names also hides where they come from at the call site
//use crate::abc::a_namespace_inside_abc::public_internal::public_crate_internal_fn;
//use crate::abc::a_namespace_inside_abc::public_internal::public_internal_fn;

//the short way: one import of the module, the calls keep the module prefix
use a_namespace_inside_abc::public_internal;

pub fn a_function_outside_namespace() {
    public_internal::public_crate_internal_fn();
    public_internal::public_internal_fn();
}

pub mod a_namespace_inside_abc {

    //the long way: the full path from the crate root, one import per function
    //`private_internal` is a direct child of this module, so it is already in scope
    //use crate::abc::a_namespace_inside_abc::private_internal::hiddenfn;
    //use crate::abc::a_namespace_inside_abc::private_internal::stillhidden;

    //the short way: no import at all, the calls name the child module

    //part of the user api
    pub fn loving_apples() {
        print!("Loving Apples");
        private_internal::hiddenfn();
        private_internal::stillhidden();
    }

    //not part of the user api
    //only accesible inside the crate
    #[allow(dead_code)]
    pub(crate) fn hate_apples() {
        print!("Loving Apples");
        private_internal::hiddenfn();
        private_internal::stillhidden();
    }

    pub mod public_internal {
        //this is not accessible outside the api library
        pub(crate) fn public_crate_internal_fn() {}

        //this is public accessible outside the crate
        //it would become a option for the api
        pub fn public_internal_fn() {}

        pub mod public_double_internal {
            pub fn halleluja() {}
        }
    }

    mod private_internal {
        //makes no difference then just pub
        pub(crate) fn hiddenfn() {}

        pub fn stillhidden() {}
    }
}
