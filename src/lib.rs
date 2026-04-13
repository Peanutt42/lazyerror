//! Usage:
//! ```rust
//! use lazyerror::{bail, lazyerror, lzerr};
//!
//! #[lazyerror]
//! fn my_fn(x: u32) -> Result<u32, MyError> {
//!     if x == 0 { bail!("zero is bad", MyError::WasZero); }
//!     if x > 100 { return Err(lzerr!("too big", MyError::TooBig)); }
//!     Ok(x * x)
//! }
//! ```

pub use lazyerror_macro::lazyerror;

/// this declares a error variant. once such a macro is called anywhere in your function, you can
/// reuse that error variant anywhere in your function without calling `lzerr!` again
///
/// its important to remember that this macro simply discards the first argument, the error msg and
/// just resolves whatever was given as the second argument. this macro only makes sense when you
/// use it with the macro attribute `lazyerror::lazyerror` in a function, where the macro searches
/// for `lzerr` and `bail` macro calls in order to generate the error enum.
#[macro_export]
macro_rules! lzerr {
	($error_msg:literal, $error_variant:path) => {
		$error_variant
	};
}

/// similar to `anyhow::bail!`, its just a macro that resolves to
/// ```rust
/// // equivalent to: bail!("error msg", Error::Variant)
/// return Err(lzerr!("error msg", Error::Variant))
/// ```
#[macro_export]
macro_rules! bail {
	($error_msg:literal, $error_variant:path) => {
		return Err($crate::lzerr!($error_msg, $error_variant))
	};
}
