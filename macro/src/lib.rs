//! Attribute macros that wrap a function's result with a crumb frame.

extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;
use syn::{self, parse_macro_input, LitStr};

fn crumb_inner(attr: TokenStream, item: TokenStream, root: bool) -> TokenStream {
    let input = parse_macro_input!(item as syn::ItemFn);
    let name = &input.sig.ident;
    let vis = &input.vis;
    let sig = &input.sig;
    let block = &input.block;
    let output = &input.sig.output;
    let attrs = &input.attrs;

    let fmt = if attr.is_empty() {
        name.to_string().replace("_", " ")
    } else {
        let lit = parse_macro_input!(attr as LitStr);
        lit.value()
    };

    let method = if root {
        quote! { with_root_crumb }
    } else {
        quote! { with_crumb }
    };

    let gen = quote! {
        #(#attrs)*
        #vis #sig {
            (|| #output {
                #block
            })().#method(|| format!(#fmt))
        }
    };

    gen.into()
}

/// Wraps the annotated function's result with a crumb frame using an optional format string.
#[proc_macro_attribute]
pub fn crumb(attr: TokenStream, item: TokenStream) -> TokenStream {
    crumb_inner(attr, item, false)
}

/// Like [`crumb`] but marks the frame as the root.
#[proc_macro_attribute]
pub fn root_crumb(attr: TokenStream, item: TokenStream) -> TokenStream {
    crumb_inner(attr, item, true)
}
