use lazyerror::{bail, lazyerror, lzerr};

// return Err(lzerr!(Variant { .. }, "error msg..."))
// lazyerror::bail!(Variant { .. }, "error msg...")

#[lazyerror(ParseError)]
fn parse_positive(s: &str) -> Result<u32, ParseError> {
    if s.is_empty() {
        return Err(lzerr!("empty", ParseError::Empty));
    }
    s.parse::<u32>()
        .map_err(|_| lzerr!("not a number", ParseError::NotANumber))
}

#[lazyerror(RangeError)]
fn validate_range(n: i32) -> Result<i32, RangeError> {
    if n < 0 {
        return Err(lzerr!("value must be >= 0", RangeError::TooSmall));
    }
    if n > 100 {
        return Err(lzerr!("value must be <= 100", RangeError::TooBig));
    }
    Ok(n)
}

#[lazyerror(FileError)]
fn open_file(path: &str) -> Result<String, FileError> {
    if path.is_empty() {
        return Err(lzerr!("file path cannot be empty", FileError::EmptyPath));
    }
    if !path.starts_with('/') {
        return Err(lzerr!("not found", FileError::NotFound));
    }
    Ok(format!("contents of {path}"))
}

#[lazyerror]
fn test_multiple_usages(t: bool) -> Result<(), MyErr> {
    if t {
        Err(lzerr!("variant msg", MyErr::Variant))
    } else {
        Err(MyErr::Variant)
    }
}

#[lazyerror]
fn test_std_result() -> ::std::result::Result<(), MyErr2> {
    Err(lzerr!("", MyErr2::Variant))
}

#[derive(Debug, PartialEq)]
enum WrapError<E> {
    Error(E),
    Other,
}

#[lazyerror(GeneratedError)]
fn test_different_output_result_type(n: i32) -> Result<(), WrapError<GeneratedError>> {
    if n == 0 {
        let error = lzerr!("zero as input is invalid", GeneratedError::InputZero);

        Err(WrapError::Error(error))
    } else if n < 0 {
        Err(WrapError::Other)
    } else {
        Ok(())
    }
}

#[lazyerror]
fn test_bail() -> Result<(), BailError> {
    bail!("bailed", BailError::Bailed);
}

#[lazyerror]
async fn test_async() -> Result<(), AsyncError> {
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;

    bail!(
        "i dont known what to do here yet...",
        AsyncError::DontKnowYet
    );
}

#[lazyerror]
fn test_full_macro_path() -> Result<(), FullMacroError> {
    lazyerror::bail!("idk", FullMacroError::Idk);
}

#[lazyerror]
fn test_dublicate_error_macros() -> Result<(), DublicateError> {
    let _ = lzerr!("", DublicateError::Dublicate);

    bail!("", DublicateError::Dublicate)
}

fn main() {
    assert_eq!(parse_positive("42"), Ok(42));
    assert_eq!(parse_positive(""), Err(ParseError::Empty));
    assert_eq!(parse_positive("abc"), Err(ParseError::NotANumber));
    assert_eq!(validate_range(50), Ok(50));
    assert_eq!(validate_range(-1), Err(RangeError::TooSmall));
    assert_eq!(validate_range(200), Err(RangeError::TooBig));
    assert!(open_file("/etc/hosts").is_ok());
    assert_eq!(open_file("relative"), Err(FileError::NotFound));
    assert_eq!(open_file(""), Err(FileError::EmptyPath));
    assert_eq!(test_multiple_usages(true), Err(MyErr::Variant));
    assert_eq!(test_std_result(), Err(MyErr2::Variant));
    assert_eq!(
        test_different_output_result_type(0),
        Err(WrapError::Error(GeneratedError::InputZero))
    );
    assert_eq!(test_bail(), Err(BailError::Bailed));

    let async_runtime = tokio::runtime::Runtime::new().unwrap();
    assert_eq!(
        async_runtime.block_on(test_async()),
        Err(AsyncError::DontKnowYet)
    );

    assert_eq!(test_full_macro_path(), Err(FullMacroError::Idk));
    assert_eq!(
        test_dublicate_error_macros(),
        Err(DublicateError::Dublicate)
    );
}
