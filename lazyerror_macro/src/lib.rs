use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{ItemFn, ReturnType, Type, parse_macro_input};

mod error_variant;
use error_variant::ErrorVariantInfo;

mod error_variant_collector;
use error_variant_collector::ErrorVariantCollector;

#[proc_macro_attribute]
pub fn lazyerror(args: TokenStream, item: TokenStream) -> TokenStream {
	let input_fn = parse_macro_input!(item as ItemFn);

	let error_type_ident: syn::Ident = if args.is_empty() {
		match extract_error_type_from_result_return_type(&input_fn.sig.output) {
			Some(error_type_ident) => error_type_ident,
			None => {
				return syn::Error::new(
					Span::call_site(),
					"#[lazyerror] could not infer error type - either specify the error type name explicitly with #[lazyerror(MyError)] or return Result<_, MyError>",
				)
				.to_compile_error()
				.into();
			}
		}
	} else {
		match syn::parse(args) {
			Ok(args) => args,
			Err(e) => return e.into_compile_error().into(),
		}
	};

	let mut collector = ErrorVariantCollector::new(error_type_ident.clone());
	syn::visit::visit_item_fn(&mut collector, &input_fn);
	if let Some(e) = collector.compile_error {
		return e.into_compile_error().into();
	}

	if collector.variants.is_empty() {
		return syn::Error::new(
			Span::call_site(),
			format!("#[lazyerror] found no `lazyerror::lzerr!(\"error msg\", {error_type_ident}::Variant)` macro usages in the function body"),
		)
		.to_compile_error()
		.into();
	}

	let variant_defs: Vec<TokenStream2> = collector
		.variants
		.keys()
		.map(syn::Ident::to_token_stream)
		.collect();

	let display_arms: Vec<TokenStream2> = collector
		.variants
		.into_iter()
		.map(|(v, variant_info)| {
			let error_msg = variant_info.error_msg;
			quote! { #error_type_ident::#v => write!(f, "{}", #error_msg) }
		})
		.collect();

	// TODO: what derives to have for the error enum
	let output = quote! {
		#input_fn

		#[derive(Debug, Clone, PartialEq, Eq, Hash)]
		pub enum #error_type_ident {
			#(#variant_defs),*
		}

		impl std::fmt::Display for #error_type_ident {
			fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
				match self {
					#(#display_arms),*
				}
			}
		}

		impl std::error::Error for #error_type_ident {}
	};

	output.into()
}

fn extract_error_type_from_result_return_type(output: &ReturnType) -> Option<syn::Ident> {
	let ty = match output {
		ReturnType::Type(_, ty) => ty,
		ReturnType::Default => return None,
	};
	let path = match ty.as_ref() {
		Type::Path(tp) => &tp.path,
		_ => return None,
	};
	let last = path.segments.last()?;
	if last.ident != "Result" {
		return None;
	}
	let args = match &last.arguments {
		syn::PathArguments::AngleBracketed(ab) => &ab.args,
		_ => return None,
	};
	// Result<Ok, Err> => we want the second argument
	let err_arg = args.get(1)?;
	let err_ty = match err_arg {
		syn::GenericArgument::Type(Type::Path(tp)) => &tp.path,
		_ => return None,
	};
	Some(err_ty.segments.last()?.ident.clone())
}
