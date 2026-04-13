use quote::ToTokens;
use std::collections::BTreeMap;
use syn::{Macro, visit::Visit};

use crate::ErrorVariantInfo;

pub(crate) struct ErrorVariantCollector {
	pub(crate) error_type: syn::Ident,
	pub(crate) variants: BTreeMap<syn::Ident, ErrorVariantInfo>,
	pub(crate) compile_error: Option<syn::Error>,
}
impl ErrorVariantCollector {
	pub(crate) fn new(error_type: syn::Ident) -> Self {
		Self {
			error_type,
			variants: BTreeMap::new(),
			compile_error: None,
		}
	}

	pub(crate) fn parse_lzerr_macro(&mut self, mac: &Macro) -> syn::Result<()> {
		// parse the macro body as `Path, "literal"`
		let (error_msg, path): (syn::LitStr, syn::Path) = {
			let parser = |input: syn::parse::ParseStream| {
				let msg: syn::LitStr = input.parse()?;
				input.parse::<syn::Token![,]>()?;
				let path: syn::Path = input.parse()?;
				Ok((msg, path))
			};
			mac.parse_body_with(parser)?
		};

		match extract_error_type_and_variant(&path) {
			Some((error_type, error_variant)) if *error_type == self.error_type => {
				let error_variant_info =
					ErrorVariantInfo::new(mac.to_token_stream(), error_msg.value());

				if let Some(existing_error_variant_info) = self.variants.get(error_variant) {
					if !error_variant_info.has_same_content(existing_error_variant_info) {
						let full_error_variant_name =
							format!("{}::{}", self.error_type, error_variant);

						let mut error = syn::Error::new_spanned(
							mac,
							format!(
								"there are multiple, different declaration for `{full_error_variant_name}`"
							),
						);
						// this is the only way to have spanned hints in stable rust, replace with
						// proc-macro-error crate and the `diagnostic!` macro when stable rust
						// support is there
						error.combine(syn::Error::new_spanned(
							&existing_error_variant_info.declaration_tokens,
							format!(
								"(hint) this is the first declaration of `{full_error_variant_name}`"
							),
						));
						return Err(error);
					}
				} else {
					self.variants
						.insert(error_variant.clone(), error_variant_info);
				}

				Ok(())
			}
			_ => {
				let variant_name = path
					.segments
					.get(1)
					.map(|p| p.ident.to_string())
					.unwrap_or("VariantName".to_string());

				Err(syn::Error::new_spanned(
					path,
					format!("expected {}::{variant_name}", self.error_type),
				))
			}
		}
	}
}
impl<'ast> Visit<'ast> for ErrorVariantCollector {
	fn visit_expr_macro(&mut self, i: &'ast syn::ExprMacro) {
		if self.compile_error.is_some() {
			return;
		}

		if is_path_a_lazyerror_macro(&i.mac.path)
			&& let Err(e) = self.parse_lzerr_macro(&i.mac)
		{
			self.compile_error = Some(e);
		}
	}

	fn visit_stmt_macro(&mut self, i: &'ast syn::StmtMacro) {
		if self.compile_error.is_some() {
			return;
		}

		if is_path_a_lazyerror_macro(&i.mac.path)
			&& let Err(e) = self.parse_lzerr_macro(&i.mac)
		{
			self.compile_error = Some(e);
		}
	}
}

/// extracts the error variant name out of `ErrorType::ErrorVariant`
fn extract_error_type_and_variant(path: &syn::Path) -> Option<(&syn::Ident, &syn::Ident)> {
	let mut segs_iter = path.segments.iter();
	let error_type = segs_iter.next()?;
	let error_variant = segs_iter.next()?;
	Some((&error_type.ident, &error_variant.ident))
}

/// checks if the path is either: `lzerr`, `bail`, `lazyerror::lzerr` or `lazyerror::bail`
fn is_path_a_lazyerror_macro(path: &syn::Path) -> bool {
	if path.is_ident("lzerr") || path.is_ident("bail") {
		return true;
	}

	let mut segs_iter = path.segments.iter();
	if let Some((namespace, macro_name)) = segs_iter.next().and_then(|namespace| {
		segs_iter
			.next()
			.map(|macro_name| (&namespace.ident, &macro_name.ident))
	}) {
		return namespace == "lazyerror" && (macro_name == "lzerr" || macro_name == "bail");
	}

	false
}
