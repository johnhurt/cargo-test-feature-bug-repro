## Bug description

The bug I am experiencing seems to have to do with how dependency features are used in crates that are part of a workspaces during testing. Specifically if one crate in the workspace uses a dependency with a feature enabled, another crate in the workspace seems to inherit that feature regardless of whether it needs/wants it.

## Reproducing the bug

This repo is a minimal example of what I found. It consists of two crates in a workspace that both use the [`foundations`](https://crates.io/crates/foundations) crate. Foundations has a feature to enable jemalloc as the global allocator. I am using that feature in the binary crate in the workspace, but not in the library crate. The library crate has an integration test that explicitly sets the global allocator to the system allocator

If you run `cargo test` at the top level of the directory, you will get this error

```
error: the `#[global_allocator]` in this crate conflicts with global allocator in: foundations
```

Which shouldn't happen because the integration test should be associated with the library crate which is not using `jemalloc` feature.

If you run `cargo test` from the `crate-with-it` directory, the test passes fine.