use lazyerror::{lazyerror, lzerr};

#[lazyerror]
fn can_fail(input: &str) -> Result<u32, MyError> {
	if input.is_empty() {
		return Err(lzerr!("empty input", MyError::EmptyInput));
	}
	let number: i64 = match input.parse() {
		Ok(number) => number,
		Err(_e) => return Err(lzerr!("parsing error", MyError::ParsingError)),
	};
	if number < 0 {
		return Err(lzerr!(
			"negative numbers are not allowed",
			MyError::NegativeNumber
		));
	}

	if number > 100 {
		Err(lzerr!(
			"too large numbers (>100) are not allowed",
			MyError::TooLarge
		))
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
