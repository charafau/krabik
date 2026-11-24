//! The Rust side: what `#[plugin]` expands a module into.
//!
//! Every struct and enum gets an implementation of `NativeValue` that makes
//! and reads the matching Kotlin and Swift objects; every trait becomes
//! functions that call the generated bridges; every view becomes a builder.

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};
use syn::{FnArg, Ident, Item, ItemMod, ReturnType, Type};

use crate::model::{self, Plugin};
use crate::names::{self, Names};

/// The module with its types made to cross, each trait turned into the
/// functions that call it, and each view into a builder.
pub fn expand(plugin: &Plugin, module: &ItemMod, names: &Names) -> TokenStream {
    let private = quote!(::krabik_ui_dsl::plugin::__private);
    let (_, items) = module.content.as_ref().expect("checked by parse");
    let mut out = Vec::new();
    for item in items {
        match item {
            Item::Use(item) => out.push(quote!(#item)),
            Item::Struct(item) if model::has(&item.attrs, "view") => {
                let view = plugin
                    .views
                    .iter()
                    .find(|view| item.ident == view.name)
                    .expect("parsed");
                out.push(view_builder(plugin, view, item, names, &private));
            }
            Item::Struct(item) => {
                let fields = named_fields(item);
                let native = native_struct(&item.ident, &fields, names, &private);
                out.push(quote! {
                    #[derive(Clone, Debug, PartialEq)]
                    #item
                    #native
                });
            }
            Item::Enum(item) => {
                let native = native_enum(item, names, &private);
                out.push(quote! {
                    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
                    #item
                    #native
                });
            }
            Item::Trait(item) => {
                let api = plugin
                    .apis
                    .iter()
                    .find(|api| item.ident == api.name)
                    .expect("parsed");
                out.push(api_functions(plugin, api, item, names, &private));
            }
            _ => unreachable!("rejected by parse"),
        }
    }
    let attrs = &module.attrs;
    let vis = &module.vis;
    let ident = &module.ident;
    quote! {
        #(#attrs)*
        #vis mod #ident {
            #(#out)*
        }
    }
}

/// A C string for a `&'static CStr`.
fn c_string(text: &str) -> TokenStream {
    let bytes = Literal::byte_string(format!("{text}\0").as_bytes());
    quote!(::krabik_ui_dsl::plugin::__private::cstr(#bytes))
}

fn named_fields(item: &syn::ItemStruct) -> Vec<(Ident, Type)> {
    item.fields
        .iter()
        .map(|field| {
            (
                field.ident.clone().expect("checked by parse"),
                field.ty.clone(),
            )
        })
        .collect()
}

/// `NativeValue` for a struct: a Kotlin data class built through its
/// constructor and read through its fields, and a Swift `NSObject`
/// subclass written and read through its properties.
fn native_struct(
    ident: &Ident,
    fields: &[(Ident, Type)],
    names: &Names,
    private: &TokenStream,
) -> TokenStream {
    let simple = ident.to_string();
    let java_class = names.java_class(&simple);
    let java_type = format!("L{java_class};");
    let objc_box = c_string(&names.objc_class(&names::objc_box(&simple)));
    let idents: Vec<&Ident> = fields.iter().map(|(ident, _)| ident).collect();
    let types: Vec<&Type> = fields.iter().map(|(_, ty)| ty).collect();
    let rust_names: Vec<String> = idents.iter().map(|ident| ident.to_string()).collect();
    let members: Vec<String> = rust_names.iter().map(|name| names::member(name)).collect();
    let getters: Vec<TokenStream> = rust_names
        .iter()
        .map(|name| c_string(&names::getter(name)))
        .collect();
    let setters: Vec<TokenStream> = rust_names
        .iter()
        .map(|name| c_string(&names::setter(name)))
        .collect();
    let native = quote!(::krabik_ui_dsl::plugin::NativeValue);
    let error = quote!(::krabik_ui_dsl::plugin::PluginError);
    let jni = quote!(#private::android::jni);
    let objc2 = quote!(#private::ios::objc2);
    quote! {
        impl #native for #ident {
            #[cfg(target_os = "android")]
            fn java_type() -> ::std::string::String {
                #java_type.to_owned()
            }

            #[cfg(target_os = "android")]
            fn to_java_object<'local>(
                &self,
                env: &mut #jni::Env<'local>,
            ) -> #jni::errors::Result<#jni::objects::JObject<'local>> {
                let args = [
                    #((<#types as #native>::java_type(), #native::to_java(&self.#idents, env)?),)*
                ];
                #private::android::construct(env, #java_class, &args)
            }

            #[cfg(target_os = "android")]
            fn from_java_object(
                env: &mut #jni::Env<'_>,
                object: &#jni::objects::JObject<'_>,
            ) -> ::std::result::Result<Self, #error> {
                ::std::result::Result::Ok(Self {
                    #(#idents: #private::android::field(env, object, #members)?,)*
                })
            }

            #[cfg(target_os = "ios")]
            type Objc = *mut #objc2::runtime::AnyObject;

            #[cfg(target_os = "ios")]
            fn to_objc(&self, keep: &mut #private::Keep) -> Self::Objc {
                #private::ios::object_arg(self, keep)
            }

            #[cfg(target_os = "ios")]
            fn from_objc(value: Self::Objc) -> ::std::result::Result<Self, #error> {
                #private::ios::object_from_arg(value)
            }

            #[cfg(target_os = "ios")]
            fn to_objc_object(
                &self,
            ) -> ::std::option::Option<#objc2::rc::Retained<#objc2::runtime::AnyObject>> {
                let object = #private::ios::new_object(#objc_box)?;
                #(#private::ios::set(&object, #setters, &self.#idents);)*
                ::std::option::Option::Some(object)
            }

            #[cfg(target_os = "ios")]
            fn from_objc_object(
                value: ::std::option::Option<&#objc2::runtime::AnyObject>,
            ) -> ::std::result::Result<Self, #error> {
                let object = #private::ios::required(value, #simple)?;
                ::std::result::Result::Ok(Self {
                    #(#idents: #private::ios::get(object, #getters)?,)*
                })
            }

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            fn to_host(&self) -> #private::HostValue {
                #private::HostValue::Record(::std::collections::BTreeMap::from([
                    #((#rust_names.to_owned(), #native::to_host(&self.#idents)),)*
                ]))
            }

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            fn from_host(value: &#private::HostValue) -> ::std::result::Result<Self, #error> {
                ::std::result::Result::Ok(Self {
                    #(#idents: value.field(#rust_names)?,)*
                })
            }
        }
    }
}

/// `NativeValue` for an enum: a Kotlin enum constant, a Swift `@objc` enum
/// with `Int32` raw values. Both follow the variants' order.
fn native_enum(item: &syn::ItemEnum, names: &Names, private: &TokenStream) -> TokenStream {
    let ident = &item.ident;
    let simple = ident.to_string();
    let java_class = names.java_class(&simple);
    let java_type = format!("L{java_class};");
    let variants: Vec<&Ident> = item.variants.iter().map(|variant| &variant.ident).collect();
    let variant_names: Vec<String> = variants.iter().map(|variant| variant.to_string()).collect();
    let indexes: Vec<Literal> = (0..variants.len())
        .map(|index| Literal::i32_unsuffixed(index as i32))
        .collect();
    let native = quote!(::krabik_ui_dsl::plugin::NativeValue);
    let error = quote!(::krabik_ui_dsl::plugin::PluginError);
    let jni = quote!(#private::android::jni);
    let objc2 = quote!(#private::ios::objc2);
    let from_index = quote! {
        match index {
            #(#indexes => ::std::result::Result::Ok(Self::#variants),)*
            other => ::std::result::Result::Err(#error::Decode(::std::format!(
                "{} has no variant {other}", #simple
            ))),
        }
    };
    let to_index = quote! {
        match self {
            #(Self::#variants => #indexes,)*
        }
    };
    quote! {
        impl #native for #ident {
            #[cfg(target_os = "android")]
            fn java_type() -> ::std::string::String {
                #java_type.to_owned()
            }

            #[cfg(target_os = "android")]
            fn to_java_object<'local>(
                &self,
                env: &mut #jni::Env<'local>,
            ) -> #jni::errors::Result<#jni::objects::JObject<'local>> {
                let variant = match self {
                    #(Self::#variants => #variant_names,)*
                };
                #private::android::enum_constant(env, #java_class, variant)
            }

            #[cfg(target_os = "android")]
            fn from_java_object(
                env: &mut #jni::Env<'_>,
                object: &#jni::objects::JObject<'_>,
            ) -> ::std::result::Result<Self, #error> {
                let index = #private::android::ordinal(env, object)?;
                #from_index
            }

            #[cfg(target_os = "ios")]
            type Objc = i32;

            #[cfg(target_os = "ios")]
            fn to_objc(&self, _keep: &mut #private::Keep) -> i32 {
                #to_index
            }

            #[cfg(target_os = "ios")]
            fn from_objc(index: i32) -> ::std::result::Result<Self, #error> {
                #from_index
            }

            #[cfg(target_os = "ios")]
            fn to_objc_object(
                &self,
            ) -> ::std::option::Option<#objc2::rc::Retained<#objc2::runtime::AnyObject>> {
                let index: i32 = #to_index;
                #native::to_objc_object(&index)
            }

            #[cfg(target_os = "ios")]
            fn from_objc_object(
                value: ::std::option::Option<&#objc2::runtime::AnyObject>,
            ) -> ::std::result::Result<Self, #error> {
                let index = <i32 as #native>::from_objc_object(value)?;
                #from_index
            }

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            fn to_host(&self) -> #private::HostValue {
                #private::HostValue::Variant(#to_index)
            }

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            fn from_host(value: &#private::HostValue) -> ::std::result::Result<Self, #error> {
                let index = value.variant()?;
                #from_index
            }
        }
    }
}

/// A trait becomes a unit struct whose associated functions make the calls.
fn api_functions(
    plugin: &Plugin,
    api: &model::Api,
    item: &syn::ItemTrait,
    names: &Names,
    private: &TokenStream,
) -> TokenStream {
    let channel = plugin.api_channel(api);
    let vis = &item.vis;
    let name = &item.ident;
    let docs = item.attrs.iter().filter(|attr| attr.path().is_ident("doc"));
    let bridge = names::bridge(&api.name);
    let java_class = names.java_class(&bridge);
    let objc_class = c_string(&names.objc_class(&bridge));
    let functions = item.items.iter().map(|member| {
        let syn::TraitItem::Fn(function) = member else {
            unreachable!("rejected by parse")
        };
        let signature = &function.sig;
        let method_name = &signature.ident;
        let method = method_name.to_string();
        let model = api
            .methods
            .iter()
            .find(|candidate| candidate.name == method)
            .expect("parsed");
        let java_method = names::member(&method);
        let selector = c_string(&names::selector(model));
        let docs = function.attrs.iter().filter(|attr| attr.path().is_ident("doc"));
        let params: Vec<_> = signature
            .inputs
            .iter()
            .map(|input| match input {
                FnArg::Typed(typed) => typed,
                FnArg::Receiver(_) => unreachable!("rejected by parse"),
            })
            .collect();
        let values: Vec<_> = params.iter().map(|param| &param.pat).collect();
        let returns = match &signature.output {
            ReturnType::Default => quote!(()),
            ReturnType::Type(_, ty) => quote!(#ty),
        };
        let target = quote! {
            static TARGET: #private::Target = #private::Target {
                channel: #channel,
                method: #method,
                java_class: #java_class,
                java_method: #java_method,
                objc_class: #objc_class,
                selector: #selector,
            };
        };
        if model.stream {
            quote! {
                #(#docs)*
                ///
                /// A stream: the application returns this from `subscriptions`
                /// and receives a message for every value. `key` tells it
                /// apart from the application's other subscriptions.
                #[allow(clippy::too_many_arguments)]
                pub fn #method_name<M: Send + 'static>(
                    key: impl Into<String>,
                    #(#params,)*
                    message: impl Fn(::std::result::Result<#returns, ::krabik_ui_dsl::plugin::PluginError>) -> M + Send + Sync + 'static,
                ) -> ::krabik_ui_dsl::command::Subscription<M> {
                    #target
                    #private::stream(key, &TARGET, (#(#values,)*), message)
                }
            }
        } else {
            quote! {
                #(#docs)*
                #[allow(clippy::too_many_arguments)]
                pub fn #method_name<M: Send + 'static>(
                    #(#params,)*
                    message: impl FnOnce(::std::result::Result<#returns, ::krabik_ui_dsl::plugin::PluginError>) -> M + Send + 'static,
                ) -> ::krabik_ui_dsl::command::Command<M> {
                    #target
                    #private::call(&TARGET, (#(#values,)*), message)
                }
            }
        }
    });
    quote! {
        #(#docs)*
        #vis struct #name;

        impl #name {
            /// The channel this API's calls travel on.
            pub const CHANNEL: &'static str = #channel;

            #(#functions)*
        }
    }
}

/// A `#[view]` struct becomes a builder like the framework's own widgets,
/// plus a `…Props` struct with the fields that are not events.
fn view_builder(
    plugin: &Plugin,
    view: &model::View,
    item: &syn::ItemStruct,
    names: &Names,
    private: &TokenStream,
) -> TokenStream {
    let registered = plugin.view_name(view);
    let vis = &item.vis;
    let name = &item.ident;
    let props_name = format_ident!("{}", names::props(&name.to_string()));
    let docs: Vec<_> = item
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .collect();
    let syn::Fields::Named(fields) = &item.fields else {
        return quote!(compile_error!("a plugin view has named fields"););
    };
    let strip = |field: &syn::Field| {
        let mut field = field.clone();
        field
            .attrs
            .retain(|attr| !attr.path().is_ident("arg") && !attr.path().is_ident("event"));
        field
    };
    let props: Vec<_> = fields
        .named
        .iter()
        .filter(|field| !model::has(&field.attrs, "event"))
        .collect();
    let events: Vec<_> = fields
        .named
        .iter()
        .filter(|field| model::has(&field.attrs, "event"))
        .collect();
    let prop_fields = props.iter().map(|field| strip(field));
    let native_props = native_struct(
        &props_name,
        &props
            .iter()
            .map(|field| (field.ident.clone().expect("named"), field.ty.clone()))
            .collect::<Vec<_>>(),
        names,
        private,
    );
    let args: Vec<_> = props
        .iter()
        .filter(|field| model::has(&field.attrs, "arg"))
        .collect();
    let arg_params = args.iter().map(|field| {
        let ident = &field.ident;
        let ty = &field.ty;
        quote!(#ident: #ty)
    });
    let initializers = props.iter().map(|field| {
        let ident = &field.ident;
        if model::has(&field.attrs, "arg") {
            quote!(#ident)
        } else {
            quote!(#ident: ::std::default::Default::default())
        }
    });
    let setters = props
        .iter()
        .filter(|field| !model::has(&field.attrs, "arg"))
        .map(|field| {
            let ident = &field.ident;
            let ty = &field.ty;
            let docs = field
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("doc"));
            quote! {
                #(#docs)*
                pub fn #ident(mut self, #ident: #ty) -> Self {
                    self.2.#ident = #ident;
                    self
                }
            }
        });
    let event_methods = events.iter().map(|field| {
        let ident = field.ident.as_ref().expect("named");
        let method = format_ident!("on_{}", ident);
        let key = ident.to_string();
        let ty = &field.ty;
        let docs = field.attrs.iter().filter(|attr| attr.path().is_ident("doc"));
        let unit = matches!(ty, syn::Type::Tuple(tuple) if tuple.elems.is_empty());
        if unit {
            quote! {
                #(#docs)*
                pub fn #method(mut self, message: M) -> Self
                where
                    M: Clone + Send + Sync + 'static,
                {
                    self.1.on(#key, move |()| message.clone());
                    self
                }
            }
        } else {
            quote! {
                #(#docs)*
                pub fn #method(mut self, message: impl Fn(#ty) -> M + Send + Sync + 'static) -> Self {
                    self.1.on(#key, message);
                    self
                }
            }
        }
    });
    let new_doc = if args.is_empty() {
        "Creates the view.".to_owned()
    } else {
        "Creates the view with its required properties.".to_owned()
    };
    let props_doc = format!("What Rust tells a [`{name}`] view.");
    quote! {
        #[doc = #props_doc]
        #[derive(Clone, Debug, PartialEq)]
        #vis struct #props_name {
            #(#prop_fields,)*
        }

        #native_props

        #(#docs)*
        #vis struct #name<M = ()>(
            ::krabik_ui_dsl::ui::RawWidget,
            #private::ViewEvents<M>,
            #props_name,
        );

        impl<M> #name<M> {
            /// The name this view is registered under on both platforms.
            pub const NAME: &'static str = #registered;

            #[doc = #new_doc]
            pub fn new(#(#arg_params),*) -> Self {
                Self(
                    #private::view(#registered),
                    ::std::default::Default::default(),
                    #props_name { #(#initializers,)* },
                )
            }

            #(#setters)*
            #(#event_methods)*
        }

        impl<M: 'static> ::std::convert::From<#name<M>> for ::krabik_ui_dsl::ui::Widget<M> {
            fn from(view: #name<M>) -> Self {
                #private::finish_view(view.0, view.2, view.1)
            }
        }

        ::krabik_ui_dsl::__style_builder!(#name);
    }
}
