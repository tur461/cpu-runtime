//! # cpu-runtime-macros
//!
//! Procedural macro crate for `cpu-runtime`. It defines the `#[cpu_runtime::main]`
//! attribute that transforms a user’s `main` function so that it runs on a Rayon
//! thread pool, optionally with a Tokio runtime installed.
//!
//! ## Attribute Details
//!
//! The attribute can be applied **only** to a function named `main`. It may be
//! synchronous or asynchronous. If asynchronous, the `tokio` flag **must** be
//! present.
//!
//! ## Supported Arguments
//!
//! | Argument         | Type            | Meaning |
//! |------------------|-----------------|---------|
//! | `tokio`          | flag            | Enable Tokio integration (requires the `tokio` feature of `cpu-runtime`). |
//! | `tokio_workers`  | integer literal | Number of worker threads for a background multi‑thread Tokio runtime. |
//! | `rayon_threads`  | integer literal | Number of threads in the Rayon global pool. |
//!
//! ## Generated Code
//!
//! The macro generates a new `fn main()` that:
//! 1. Calls `cpu_runtime::configure_rayon(rayon_threads)`.
//! 2. Calls `cpu_runtime::rayon_pool().install(|| { ... })` to place the user’s
//!    code on a Rayon worker thread.
//! 3. Inside the `install` closure, optionally sets up a Tokio runtime
//!    (multi‑thread for sync `main`, single‑thread for `async fn main`) and
//!    enters it.
//!
//! ### Sync main, no Tokio
//! Expands to `pool.install(|| { #block })`.
//!
//! ### Sync main with Tokio
//! Expands to `pool.install(|| { let _tokio_rt = ...; let _guard = ...; #block })`.
//!
//! ### Async main with Tokio
//! Expands to `pool.install(|| { let rt = ...; let _guard = ...; rt.block_on(async { #block }) })`.
//!
//! ## Error Handling
//!
//! - **Wrong function name**: yields `"only the main function can be annotated"`.
//! - **Async without `tokio` flag**: yields `"async main requires the \`tokio\` attribute flag, e.g. #[main(tokio)]"`.
//! - **Unrecognised arguments**: yields `"unexpected attribute argument"`.
//! - **Missing `tokio` feature at link time**: the generated code references
//!   `cpu_runtime::tokio_rt`, which does not exist without the feature. The
//!   compiler will emit an `E0433` error.
//!
//! ## Example Usage
//!
//! ```rust,no_run
//! use cpu_runtime::main;
//!
//! #[main(rayon_threads = 4)]
//! fn main() { /* ... */ }
//!
//! #[main(tokio, tokio_workers = 2)]
//! fn main() { /* ... */ }
//!
//! #[main(tokio)]
//! async fn main() { /* ... */ }
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Expr, ExprLit, ItemFn, Lit, Meta, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

/// Holds the parsed attribute arguments of `#[cpu_runtime::main(...)]`.
///
/// All fields are optional and default to `false`/`None`.
///
/// # Parsing
///
/// Implemented via `syn::parse::Parse`. It accepts a comma‑separated list of
/// identifiers (`tokio`) and name‑value pairs (`tokio_workers = 2`).
///
/// Unrecognised arguments cause a compile‑time error with the message
/// `"unexpected attribute argument"`.
///
/// # Examples
///
/// ```rust,ignore
/// // Valid: #[main(tokio, tokio_workers = 4, rayon_threads = 2)]
/// ```
#[derive(Default)]
struct MainArgs {
    tokio: bool,
    tokio_workers: Option<usize>,
    rayon_threads: Option<usize>,
}

impl Parse for MainArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut args = MainArgs::default();
        // The attribute content is a comma‑separated list of Meta items.
        let metas: Vec<Meta> = input
            .parse_terminated(Meta::parse, Token![,])?
            .into_iter()
            .collect();
        for meta in metas {
            match meta {
                Meta::Path(path) if path.is_ident("tokio") => {
                    args.tokio = true;
                }
                Meta::NameValue(ref nv) => {
                    if nv.path.is_ident("tokio_workers") {
                        if let Lit::Int(lit) = extract_lit_from_expr(&nv.value)? {
                            args.tokio_workers = Some(lit.base10_parse()?);
                        } else {
                            return Err(syn::Error::new_spanned(
                                &nv.value,
                                "expected integer literal",
                            ));
                        }
                    } else if nv.path.is_ident("rayon_threads") {
                        if let Lit::Int(lit) = extract_lit_from_expr(&nv.value)? {
                            args.rayon_threads = Some(lit.base10_parse()?);
                        } else {
                            return Err(syn::Error::new_spanned(
                                &nv.value,
                                "expected integer literal",
                            ));
                        }
                    } else {
                        return Err(syn::Error::new_spanned(
                            &meta,
                            "unexpected attribute argument",
                        ));
                    }
                }
                _ => {
                    return Err(syn::Error::new_spanned(
                        meta,
                        "unexpected attribute argument",
                    ));
                }
            }
        }
        Ok(args)
    }
}

/// Extracts a `Lit` from a `syn::Expr` that must be an `Expr::Lit`.
///
/// In syn 2.0, `MetaNameValue.value` is an `Expr`, not a `Lit`. This helper
/// ensures that only literal expressions (like `4`) are accepted for integer
/// arguments. If the expression is not a literal, an error is returned.
fn extract_lit_from_expr(expr: &Expr) -> syn::Result<&Lit> {
    if let Expr::Lit(ExprLit { lit, .. }) = expr {
        Ok(lit)
    } else {
        Err(syn::Error::new_spanned(expr, "expected literal"))
    }
}

/// Transforms the user’s `main` function into one that runs on a Rayon thread pool.
///
/// This attribute must be applied to a function named `main`. It accepts optional
/// arguments to control Rayon and Tokio configuration.
///
/// # Parameters
///
/// The attribute arguments are parsed as a comma‑separated list; see the
/// [module‑level documentation](self) for a full description.
///
/// # Generated Code
///
/// The original function’s visibility and body are preserved. The wrapper:
///
/// 1. Configures the Rayon pool with the requested thread count.
/// 2. Calls `pool.install(...)` to run the original code on a Rayon worker.
/// 3. Optionally sets up a Tokio runtime inside the `install` closure.
///
/// # Errors
///
/// Emits a compile‑time error if:
///
/// - The function is not named `main`.
/// - It is `async fn main` but the `tokio` flag is missing.
/// - The attribute contains an unrecognised argument.
///
/// # Examples
///
/// Basic usage – runs on a Rayon thread:
///
/// ```rust,no_run
/// use cpu_runtime::main;
///
/// #[main]
/// fn main() {
///     // This runs on a Rayon worker thread.
///     println!("Hello from Rayon!");
/// }
/// ```
///
/// With a background Tokio runtime:
///
/// ```rust,no_run
/// use cpu_runtime::main;
///
/// #[main(tokio, tokio_workers = 4)]
/// fn main() {
///     let handle = cpu_runtime::spawn(async { 42 });
///     let result = cpu_runtime::block_on(handle).unwrap();
///     println!("{result}");
/// }
/// ```
///
/// Async main on Rayon with Tokio:
///
/// ```rust,no_run
/// use cpu_runtime::main;
///
/// #[main(tokio)]
/// async fn main() {
///     tokio::time::sleep(std::time::Duration::from_millis(1)).await;
///     println!("Async main on Rayon!");
/// }
/// ```
#[proc_macro_attribute]
pub fn main(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as MainArgs);
    let input = parse_macro_input!(item as ItemFn);

    let sig = &input.sig;
    if sig.ident != "main" {
        return syn::Error::new_spanned(&sig.ident, "only the main function can be annotated")
            .to_compile_error()
            .into();
    }

    let is_async = sig.asyncness.is_some();
    let block = &input.block;
    let vis = &input.vis;

    // Reject async main without the tokio flag
    if is_async && !args.tokio {
        return syn::Error::new_spanned(
            &input.sig,
            "async main requires the `tokio` attribute flag, e.g. #[main(tokio)]",
        )
        .to_compile_error()
        .into();
    }

    // Build the inner code block (the part that goes inside pool.install)
    let tokio_setup = if args.tokio {
        if is_async {
            // Async main: single‑threaded Tokio runtime on the Rayon thread
            quote! {
                let rt = ::cpu_runtime::tokio_rt::TokioRuntime::new_single_threaded();
                let _guard = rt.enter();
                rt.block_on(async { #block });
            }
        } else {
            // Sync main: spawn a background multi‑thread Tokio runtime
            let workers_init = if let Some(w) = args.tokio_workers {
                quote! { Some(#w) }
            } else {
                quote! { None }
            };
            quote! {
                let _tokio_rt = ::cpu_runtime::tokio_rt::TokioRuntime::new(#workers_init);
                let _tokio_guard = _tokio_rt.enter();  // make it the default runtime for spawn()
                // User's sync code runs here; they can call cpu_runtime::spawn(...)
                #block
            }
        }
    } else {
        // No tokio at all – simply the user’s block
        quote! { #block }
    };

    let rayon_threads_init = if let Some(n) = args.rayon_threads {
        quote! { Some(#n) }
    } else {
        quote! { None }
    };

    // Assemble the final main function
    let expanded = quote! {
        #vis fn main() {
            ::cpu_runtime::configure_rayon(#rayon_threads_init);
            let pool = ::cpu_runtime::rayon_pool();
            pool.install(|| {
                #tokio_setup
            });
        }
    };

    TokenStream::from(expanded)
}
