//! `#[derive(Routes)]` for krabik-router: turns an enum whose variants carry
//! `#[route("/path/:param")]` into a `krabik_router::Routes`, which parses
//! a path into a variant and writes a variant back as its path.
//!
//! Use it through `krabik_router::Routes`, which re-exports it.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Ident, LitStr, parse_macro_input};

/// Derives `krabik_router::Routes` for an enum of pages.
///
/// Every variant needs `#[route("…")]`. A segment `:name` is a parameter,
/// read into the variant's field `name` with `FromStr` and written with
/// `Display`. `transition = Fade` (or `None`, `Slide`) chooses how the
/// screen arrives.
///
/// ```ignore
/// #[derive(Clone, Debug, PartialEq, Routes)]
/// enum Page {
///     #[route("/")]
///     Home,
///     #[route("/notes/:id")]
///     Note { id: u32 },
///     #[route("/settings", transition = Fade)]
///     Settings,
/// }
/// ```
#[proc_macro_derive(Routes, attributes(route))]
pub fn derive_routes(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// One segment of a route's pattern.
#[derive(Clone, Debug, PartialEq)]
enum Segment {
    /// Text the path must have here.
    Static(String),
    /// A parameter, read into the field of that name.
    Param(String),
}

/// A variant with its parsed `#[route]` attribute.
struct RouteVariant {
    ident: Ident,
    segments: Vec<Segment>,
    /// The variant has named fields, as opposed to none.
    named: bool,
    transition: Option<Ident>,
}

impl RouteVariant {
    /// How many segments are fixed text; more specific patterns are tried
    /// first, so `/notes/new` wins over `/notes/:id`.
    fn static_count(&self) -> usize {
        self.segments
            .iter()
            .filter(|segment| matches!(segment, Segment::Static(_)))
            .count()
    }

    /// The pattern with parameter names left out, to find two variants
    /// that match the same paths.
    fn shape(&self) -> String {
        self.segments
            .iter()
            .map(|segment| match segment {
                Segment::Static(text) => text.clone(),
                Segment::Param(_) => ":".to_owned(),
            })
            .collect::<Vec<_>>()
            .join("/")
    }
}

fn expand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "#[derive(Routes)] is for an enum with one variant per page",
        ));
    };
    if data.variants.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "#[derive(Routes)] needs at least one variant with #[route(\"/…\")]",
        ));
    }

    let mut errors: Option<syn::Error> = None;
    let mut push_error = |error: syn::Error| match &mut errors {
        Some(all) => all.combine(error),
        None => errors = Some(error),
    };

    let mut routes = Vec::new();
    for variant in &data.variants {
        match route_variant(variant) {
            Ok(route) => routes.push(route),
            Err(error) => push_error(error),
        }
    }
    for (index, route) in routes.iter().enumerate() {
        if let Some(earlier) = routes[..index]
            .iter()
            .find(|earlier| earlier.shape() == route.shape())
        {
            push_error(syn::Error::new_spanned(
                &route.ident,
                format!(
                    "`{}` matches the same paths as `{}`; give one of them another pattern",
                    route.ident, earlier.ident
                ),
            ));
        }
    }
    if let Some(errors) = errors {
        return Err(errors);
    }

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // The most specific patterns first; otherwise in declaration order.
    let mut by_specificity: Vec<&RouteVariant> = routes.iter().collect();
    by_specificity.sort_by_key(|route| std::cmp::Reverse(route.static_count()));
    let parsers = by_specificity.iter().map(|route| parser(route));
    let writers = routes.iter().map(writer);
    let transitions = routes.iter().filter_map(|route| {
        let transition = route.transition.as_ref()?;
        let ident = &route.ident;
        let pattern = if route.named {
            quote! { Self::#ident { .. } }
        } else {
            quote! { Self::#ident }
        };
        Some(quote! { #pattern => ::krabik_router::ScreenTransition::#transition, })
    });

    Ok(quote! {
        impl #impl_generics ::krabik_router::Routes for #name #ty_generics #where_clause {
            fn parse(path: &str) -> ::core::option::Option<Self> {
                let segments = ::krabik_router::__private::segments(path);
                let segments: ::std::vec::Vec<&str> =
                    segments.iter().map(::std::string::String::as_str).collect();
                #(#parsers)*
                ::core::option::Option::None
            }

            fn path(&self) -> ::std::string::String {
                match self {
                    #(#writers)*
                }
            }

            fn transition(&self) -> ::krabik_router::ScreenTransition {
                #[allow(unreachable_patterns)]
                match self {
                    #(#transitions)*
                    _ => ::krabik_router::ScreenTransition::Slide,
                }
            }
        }
    })
}

/// Reads a variant's `#[route]` attribute and checks it against the
/// variant's fields.
fn route_variant(variant: &syn::Variant) -> syn::Result<RouteVariant> {
    let mut found = None;
    for attr in variant
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("route"))
    {
        if found.is_some() {
            return Err(syn::Error::new_spanned(
                attr,
                "a variant has one #[route]; make another variant for another path",
            ));
        }
        let mut pattern: Option<LitStr> = None;
        let mut transition = None;
        attr.parse_args_with(|input: syn::parse::ParseStream<'_>| {
            pattern = Some(input.parse()?);
            while !input.is_empty() {
                input.parse::<syn::Token![,]>()?;
                if input.is_empty() {
                    break;
                }
                let key: Ident = input.parse()?;
                if key != "transition" {
                    return Err(syn::Error::new_spanned(
                        &key,
                        "unknown option; the only one is `transition = Slide | Fade | None`",
                    ));
                }
                input.parse::<syn::Token![=]>()?;
                let value: Ident = input.parse()?;
                if !["Slide", "Fade", "None"].contains(&value.to_string().as_str()) {
                    return Err(syn::Error::new_spanned(
                        &value,
                        "the transition is `Slide`, `Fade` or `None`",
                    ));
                }
                transition = Some(value);
            }
            Ok(())
        })?;
        found = Some((pattern.expect("parsed above"), transition));
    }
    let Some((pattern, transition)) = found else {
        return Err(syn::Error::new_spanned(
            &variant.ident,
            format!(
                "`{}` needs #[route(\"/…\")]: the path it is shown at",
                variant.ident
            ),
        ));
    };

    let segments = segments(&pattern)?;
    let params: Vec<&String> = segments
        .iter()
        .filter_map(|segment| match segment {
            Segment::Param(name) => Some(name),
            Segment::Static(_) => None,
        })
        .collect();

    let (named, fields): (bool, Vec<String>) = match &variant.fields {
        Fields::Unit => (false, Vec::new()),
        Fields::Named(fields) => (
            true,
            fields
                .named
                .iter()
                .map(|field| field.ident.as_ref().expect("named").to_string())
                .collect(),
        ),
        Fields::Unnamed(_) => {
            return Err(syn::Error::new_spanned(
                &variant.fields,
                "give the fields names, the same as the path's parameters: `Note { id: u32 }` for `/notes/:id`",
            ));
        }
    };
    for param in &params {
        if !fields.contains(param) {
            return Err(syn::Error::new_spanned(
                &pattern,
                format!(
                    "the path has `:{param}` but `{}` has no field `{param}`",
                    variant.ident
                ),
            ));
        }
    }
    for field in &fields {
        if !params.contains(&field) {
            return Err(syn::Error::new_spanned(
                &variant.fields,
                format!(
                    "`{}` has the field `{field}` but the path has no `:{field}` to read it from",
                    variant.ident
                ),
            ));
        }
    }

    Ok(RouteVariant {
        ident: variant.ident.clone(),
        segments,
        named,
        transition,
    })
}

/// Splits a `#[route]` pattern into segments, checking its form.
fn segments(pattern: &LitStr) -> syn::Result<Vec<Segment>> {
    let text = pattern.value();
    let Some(rest) = text.strip_prefix('/') else {
        return Err(syn::Error::new_spanned(
            pattern,
            "a route starts with `/`, such as \"/notes/:id\"",
        ));
    };
    if rest.is_empty() {
        return Ok(Vec::new());
    }
    let mut segments = Vec::new();
    for part in rest.split('/') {
        if part.is_empty() {
            return Err(syn::Error::new_spanned(
                pattern,
                "a route has no empty segments: no `//` and no `/` at the end",
            ));
        }
        if let Some(name) = part.strip_prefix(':') {
            if syn::parse_str::<Ident>(name).is_err() {
                return Err(syn::Error::new_spanned(
                    pattern,
                    format!("`:{name}` needs a field name after the `:`"),
                ));
            }
            if segments.contains(&Segment::Param(name.to_owned())) {
                return Err(syn::Error::new_spanned(
                    pattern,
                    format!("`:{name}` appears twice in the path"),
                ));
            }
            segments.push(Segment::Param(name.to_owned()));
        } else {
            segments.push(Segment::Static(part.to_owned()));
        }
    }
    Ok(segments)
}

/// The code that tries one variant on the path's segments.
fn parser(route: &RouteVariant) -> TokenStream2 {
    let ident = &route.ident;
    let slots = route.segments.iter().map(|segment| match segment {
        Segment::Static(text) => quote! { #text },
        Segment::Param(name) => {
            let slot = format_ident!("__{}", name);
            quote! { #slot }
        }
    });
    let value = if route.named {
        let fields = route.segments.iter().filter_map(|segment| match segment {
            Segment::Param(name) => {
                let field = Ident::new(name, Span::call_site());
                let slot = format_ident!("__{}", name);
                Some(quote! {
                    #field: ::core::str::FromStr::from_str(#slot).ok()?
                })
            }
            Segment::Static(_) => None,
        });
        quote! { Self::#ident { #(#fields),* } }
    } else {
        quote! { Self::#ident }
    };
    quote! {
        #[allow(unused_variables)]
        if let [#(#slots),*] = segments.as_slice() {
            let read = || -> ::core::option::Option<Self> { ::core::option::Option::Some(#value) };
            if let ::core::option::Option::Some(route) = read() {
                return ::core::option::Option::Some(route);
            }
        }
    }
}

/// The match arm that writes one variant as its path.
fn writer(route: &RouteVariant) -> TokenStream2 {
    let ident = &route.ident;
    let pattern = if route.named {
        let fields = route.segments.iter().filter_map(|segment| match segment {
            Segment::Param(name) => Some(Ident::new(name, Span::call_site())),
            Segment::Static(_) => None,
        });
        quote! { Self::#ident { #(#fields),* } }
    } else {
        quote! { Self::#ident }
    };
    if route.segments.is_empty() {
        return quote! { #pattern => ::std::string::String::from("/"), };
    }
    let parts = route.segments.iter().map(|segment| match segment {
        Segment::Static(text) => quote! {
            path.push('/');
            path.push_str(#text);
        },
        Segment::Param(name) => {
            let field = Ident::new(name, Span::call_site());
            quote! {
                path.push('/');
                path.push_str(&::krabik_router::__private::encode(&::std::string::ToString::to_string(#field)));
            }
        }
    });
    quote! {
        #pattern => {
            let mut path = ::std::string::String::new();
            #(#parts)*
            path
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand_str(input: TokenStream2) -> Result<String, String> {
        let input: DeriveInput = syn::parse2(input).unwrap();
        expand(&input)
            .map(|code| code.to_string())
            .map_err(|error| error.to_string())
    }

    #[test]
    fn a_page_enum_gets_a_parser_and_a_writer() {
        let code = expand_str(quote! {
            enum Page {
                #[route("/")]
                Home,
                #[route("/notes/:id")]
                Note { id: u32 },
                #[route("/notes/new", transition = Fade)]
                NewNote,
            }
        })
        .unwrap();
        assert!(
            code.contains("impl :: krabik_router :: Routes for Page"),
            "{code}"
        );
        assert!(code.contains("[\"notes\" , __id]"), "{code}");
        // The fixed path is tried before the one with a parameter.
        let new = code.find("[\"notes\" , \"new\"]").unwrap();
        let note = code.find("[\"notes\" , __id]").unwrap();
        assert!(new < note);
        assert!(code.contains("ScreenTransition :: Fade"));
    }

    #[test]
    fn mistakes_are_reported_in_plain_words() {
        let error = |input| expand_str(input).unwrap_err();
        assert!(
            error(quote! { enum P { #[route("/notes/:id")] Note } }).contains("has no field `id`")
        );
        assert!(
            error(quote! { enum P { #[route("/notes")] Note { id: u32 } } })
                .contains("no `:id` to read it from")
        );
        assert!(
            error(
                quote! { enum P { #[route("/a/:x")] A { x: u8 }, #[route("/a/:y")] B { y: u8 } } }
            )
            .contains("matches the same paths as `A`")
        );
        assert!(error(quote! { enum P { #[route("notes")] N } }).contains("starts with `/`"));
        assert!(error(quote! { enum P { N } }).contains("needs #[route"));
        assert!(error(quote! { enum P { #[route("/a//b")] N } }).contains("no empty segments"));
        assert!(
            error(quote! { enum P { #[route("/a/:x")] A(u8) } }).contains("give the fields names")
        );
        assert!(
            error(quote! { enum P { #[route("/", transition = Spin)] A } })
                .contains("`Slide`, `Fade` or `None`")
        );
        assert!(error(quote! { struct P; }).contains("is for an enum"));
    }
}
