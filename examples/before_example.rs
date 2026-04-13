#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MyError {
	EmptyInput,
	ParsingError,
	NegativeNumber,
	TooLarge,
}
impl std::fmt::Display for MyError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EmptyInput => write!(f, "empty input"),
			Self::ParsingError => write!(f, "parsing error"),
			Self::NegativeNumber => write!(f, "negative numbers are not allowed"),
			Self::TooLarge => write!(f, "too large numbers (>100) are not allowed"),
		}
	}
}
impl std::error::Error for MyError {}

fn can_fail(input: &str) -> Result<u32, MyError> {
	if input.is_empty() {
		return Err(MyError::EmptyInput);
	}
	let number: i64 = match input.parse() {
		Ok(number) => number,
		Err(_e) => return Err(MyError::ParsingError),
	};
	if number < 0 {
		return Err(MyError::NegativeNumber);
	}

	if number > 100 {
		Err(MyError::TooLarge)
	} else {
		Ok(number as u32)
	}
}

fn main() -> Result<(), MyError> {
	assert_eq!(can_fail(""), Err(MyError::EmptyInput));
	assert_eq!(can_fail("abc"), Err(MyError::ParsingError));
	assert_eq!(can_fail("-1"), Err(MyError::NegativeNumber));
	assert_eq!(can_fail("5000"), Err(MyError::TooLarge));
	assert_eq!(can_fail("42"), Ok(42));

	Ok(())
}
