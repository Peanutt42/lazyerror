#[derive(Debug)]
pub(crate) struct ErrorVariantInfo {
	/// tokens of the macro call (either a `lzerr` or a `bail`) that declared this error variant
	pub(crate) declaration_tokens: proc_macro2::TokenStream,
	pub(crate) error_msg: String,
	// TODO: support StructVariant for error enum variants
	// variant_struct_body: Option<()>,
}
impl ErrorVariantInfo {
	pub(crate) fn new(declaration_tokens: proc_macro2::TokenStream, error_msg: String) -> Self {
		Self {
			declaration_tokens,
			error_msg,
			// variant_struct_body: None,
		}
	}

	pub(crate) fn has_same_content(&self, other: &Self) -> bool {
		self.error_msg == other.error_msg
	}
}
