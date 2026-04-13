# lazyerror

simple proc macro to define enum error variants inline in your code.

### Usage

```rust
use lazyerror::{lazyerror, lzerr};

#[lazyerror]
fn may_fail(n: isize) -> Result<n, MyError> {
    if n == 0 {
        return Err(lzerr!("n was zero", MyError::Zero));
    }
    if n < 0 {
        return Err(lzerr!("n negative", MyError::Negative));
    }
    if n > 1000 {
        Err(lzerr!("n too large (>1000)", MyError::TooLarge))
    } else {
        Ok(n * n)
    }
}
```

### Before vs. After

see [](./examples/before_example.rs) and [](./examples/after_example.rs)

### TODO

- [X] add a anyhow::bail! like macro
- [ ] fix dublicate proc macro errors, i think they come from the storing of compile_error and final returning of that error in the proc-macro attribute
- [ ] support StructVariants as error variants
- [ ] make sure most variants of Results get handled, not just the `::std::result::Result<Ok, Err>`
- [ ] support auto generating the variant name from the error msg if possible
- [ ] support thiserror style formatting
