use crate_with_it::exported_function;
use std::alloc::System;

// This is here as a fast check to whether the features from `foundations` are
// applied correctly
#[global_allocator]
static GLOBAL: System = System;

#[test]
fn test() {
    exported_function();
}
