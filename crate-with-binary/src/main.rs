use crate_with_it::exported_function;

fn main() {
    exported_function();
}

#[test]
fn test() {
    exported_function();
}
