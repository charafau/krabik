//! A plugin's API, read from its Rust module.

use syn::spanned::Spanned;
use syn::{
    Attribute, Error, Fields, FnArg, GenericArgument, Item, ItemMod, Pat, PathArguments,
    ReturnType, Type,
};

/// Everything a `#[plugin]` module declares.
#[derive(Clone, Debug, PartialEq)]
pub struct Plugin {
    /// The prefix of every channel and view name, e.g. `krabik.permissions`.
    pub channel: String,
    /// Structs and enums that cross the bridge.
    pub types: Vec<TypeDef>,
    /// Traits: calls and streams.
    pub apis: Vec<Api>,
    /// Structs marked `#[view]`.
    pub views: Vec<View>,
}

/// A struct or an enum without data.
#[derive(Clone, Debug, PartialEq)]
pub enum TypeDef {
    Struct {
        name: String,
        docs: Vec<String>,
        fields: Vec<Field>,
    },
    Enum {
        name: String,
        docs: Vec<String>,
        variants: Vec<Variant>,
    },
}

impl TypeDef {
    pub fn name(&self) -> &str {
        match self {
            TypeDef::Struct { name, .. } | TypeDef::Enum { name, .. } => name,
        }
    }
}

/// One variant of an enum.
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: String,
    pub docs: Vec<String>,
}

/// A named value: a struct field, a parameter, a view property or event.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub docs: Vec<String>,
    pub ty: Ty,
}

/// The types that can cross the bridge.
#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Unit,
    Bool,
    I32,
    I64,
    F64,
    String,
    /// `Vec<u8>`: `ByteArray` and `Data`.
    Bytes,
    Vec(Box<Ty>),
    Option(Box<Ty>),
    /// A map with string keys.
    Map(Box<Ty>),
    /// A struct or enum declared in the same module.
    Named(String),
}

/// A trait of calls and streams. Its channel is `{plugin channel}.{name}`.
#[derive(Clone, Debug, PartialEq)]
pub struct Api {
    pub name: String,
    pub docs: Vec<String>,
    pub methods: Vec<Method>,
}

/// One call or stream.
#[derive(Clone, Debug, PartialEq)]
pub struct Method {
    pub name: String,
    pub docs: Vec<String>,
    pub params: Vec<Field>,
    pub returns: Ty,
    /// Marked `#[stream]`: many values instead of one answer.
    pub stream: bool,
}

/// A native view. It is registered as `{plugin channel}.{name}`.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub name: String,
    pub docs: Vec<String>,
    /// What Rust tells the view; `arg` ones are constructor arguments.
    pub props: Vec<(Field, bool)>,
    /// What the view reports.
    pub events: Vec<Field>,
}

impl Plugin {
    /// The channel of trait `api`.
    pub fn api_channel(&self, api: &Api) -> String {
        format!("{}.{}", self.channel, api.name)
    }

    /// The name view `view` is registered under.
    pub fn view_name(&self, view: &View) -> String {
        format!("{}.{}", self.channel, view.name)
    }

    /// Whether `name` is an enum of this plugin.
    pub fn is_enum(&self, name: &str) -> bool {
        self.types
            .iter()
            .any(|ty| matches!(ty, TypeDef::Enum { name: n, .. } if n == name))
    }
}

/// The most parameters a call or stream takes: the framework passes
/// arguments as a tuple, implemented up to this size.
pub const MAX_PARAMS: usize = 8;

/// Reads the module. `channel` comes from the attribute.
pub fn parse(module: &ItemMod, channel: String) -> syn::Result<Plugin> {
    let Some((_, items)) = &module.content else {
        return Err(Error::new(
            module.span(),
            "a plugin module must be inline: `pub mod api { ... }`",
        ));
    };
    let mut plugin = Plugin {
        channel,
        types: Vec::new(),
        apis: Vec::new(),
        views: Vec::new(),
    };
    for item in items {
        match item {
            Item::Use(_) => {}
            Item::Struct(item) if has(&item.attrs, "view") => {
                let mut props = Vec::new();
                let mut events = Vec::new();
                for field in named_fields(&item.fields, item.span())? {
                    let parsed = Field {
                        name: field.ident.as_ref().expect("named").to_string(),
                        docs: docs(&field.attrs),
                        ty: ty(&field.ty)?,
                    };
                    if has(&field.attrs, "event") {
                        events.push(parsed);
                    } else {
                        props.push((parsed, has(&field.attrs, "arg")));
                    }
                }
                plugin.views.push(View {
                    name: item.ident.to_string(),
                    docs: docs(&item.attrs),
                    props,
                    events,
                });
            }
            Item::Struct(item) => {
                let fields = named_fields(&item.fields, item.span())?
                    .iter()
                    .map(|field| {
                        Ok(Field {
                            name: field.ident.as_ref().expect("named").to_string(),
                            docs: docs(&field.attrs),
                            ty: ty(&field.ty)?,
                        })
                    })
                    .collect::<syn::Result<_>>()?;
                plugin.types.push(TypeDef::Struct {
                    name: item.ident.to_string(),
                    docs: docs(&item.attrs),
                    fields,
                });
            }
            Item::Enum(item) => {
                let mut variants = Vec::new();
                for variant in &item.variants {
                    if !matches!(variant.fields, Fields::Unit) {
                        return Err(Error::new(
                            variant.span(),
                            "plugin enums cannot carry data yet; use a struct",
                        ));
                    }
                    variants.push(Variant {
                        name: variant.ident.to_string(),
                        docs: docs(&variant.attrs),
                    });
                }
                plugin.types.push(TypeDef::Enum {
                    name: item.ident.to_string(),
                    docs: docs(&item.attrs),
                    variants,
                });
            }
            Item::Trait(item) => {
                let mut methods = Vec::new();
                for member in &item.items {
                    let syn::TraitItem::Fn(function) = member else {
                        return Err(Error::new(
                            member.span(),
                            "a plugin trait only declares functions",
                        ));
                    };
                    let signature = &function.sig;
                    if function.default.is_some() {
                        return Err(Error::new(function.span(), "a plugin function has no body"));
                    }
                    let mut params = Vec::new();
                    for input in &signature.inputs {
                        let FnArg::Typed(typed) = input else {
                            return Err(Error::new(
                                input.span(),
                                "a plugin function takes no `self`: it is a call into native code",
                            ));
                        };
                        let Pat::Ident(name) = &*typed.pat else {
                            return Err(Error::new(typed.pat.span(), "name the parameter"));
                        };
                        params.push(Field {
                            name: name.ident.to_string(),
                            docs: Vec::new(),
                            ty: ty(&typed.ty)?,
                        });
                    }
                    if params.len() > MAX_PARAMS {
                        return Err(Error::new(
                            signature.inputs.span(),
                            format!(
                                "a plugin function takes at most {MAX_PARAMS} parameters; pass a struct instead"
                            ),
                        ));
                    }
                    let returns = match &signature.output {
                        ReturnType::Default => Ty::Unit,
                        ReturnType::Type(_, returned) => ty(returned)?,
                    };
                    methods.push(Method {
                        name: signature.ident.to_string(),
                        docs: docs(&function.attrs),
                        params,
                        returns,
                        stream: has(&function.attrs, "stream"),
                    });
                }
                plugin.apis.push(Api {
                    name: item.ident.to_string(),
                    docs: docs(&item.attrs),
                    methods,
                });
            }
            other => {
                return Err(Error::new(
                    other.span(),
                    "a plugin module holds structs, enums, traits and `use` items",
                ));
            }
        }
    }
    check_names(&plugin, module)?;
    Ok(plugin)
}

/// Every named type is declared in the module.
fn check_names(plugin: &Plugin, module: &ItemMod) -> syn::Result<()> {
    fn names(ty: &Ty, out: &mut Vec<String>) {
        match ty {
            Ty::Vec(inner) | Ty::Option(inner) | Ty::Map(inner) => names(inner, out),
            Ty::Named(name) => out.push(name.clone()),
            _ => {}
        }
    }
    let mut used = Vec::new();
    for ty in &plugin.types {
        if let TypeDef::Struct { fields, .. } = ty {
            fields.iter().for_each(|field| names(&field.ty, &mut used));
        }
    }
    for api in &plugin.apis {
        for method in &api.methods {
            method
                .params
                .iter()
                .for_each(|field| names(&field.ty, &mut used));
            names(&method.returns, &mut used);
        }
    }
    for view in &plugin.views {
        view.props
            .iter()
            .for_each(|(field, _)| names(&field.ty, &mut used));
        view.events
            .iter()
            .for_each(|field| names(&field.ty, &mut used));
    }
    for name in used {
        if !plugin.types.iter().any(|ty| ty.name() == name) {
            return Err(Error::new(
                module.ident.span(),
                format!(
                    "`{name}` is not declared in the plugin module; only its own structs and enums can cross the bridge"
                ),
            ));
        }
    }
    Ok(())
}

fn named_fields(fields: &Fields, span: proc_macro2::Span) -> syn::Result<Vec<&syn::Field>> {
    match fields {
        Fields::Named(named) => Ok(named.named.iter().collect()),
        Fields::Unit => Ok(Vec::new()),
        Fields::Unnamed(_) => Err(Error::new(span, "plugin structs have named fields")),
    }
}

/// Whether one of `attrs` is `#[name]` or `#[name(...)]`.
pub(crate) fn has(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident(name))
}

/// The `///` lines of an item, without the leading space.
fn docs(attrs: &[Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| match &attr.meta {
            syn::Meta::NameValue(value) => match &value.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(text),
                    ..
                }) => Some(
                    text.value()
                        .strip_prefix(' ')
                        .map(str::to_owned)
                        .unwrap_or_else(|| text.value()),
                ),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

fn ty(ty: &Type) -> syn::Result<Ty> {
    let unsupported = || {
        Error::new(
            ty.span(),
            "unsupported plugin type: use bool, i32, i64, f64, String, Vec<u8>, Vec<T>, Option<T>, HashMap<String, T>, or a struct or enum of the plugin",
        )
    };
    match ty {
        Type::Tuple(tuple) if tuple.elems.is_empty() => Ok(Ty::Unit),
        Type::Path(path) if path.qself.is_none() => {
            let segment = path.path.segments.last().ok_or_else(unsupported)?;
            let arguments: Vec<&Type> = match &segment.arguments {
                PathArguments::None => Vec::new(),
                PathArguments::AngleBracketed(angle) => angle
                    .args
                    .iter()
                    .map(|argument| match argument {
                        GenericArgument::Type(ty) => Ok(ty),
                        _ => Err(unsupported()),
                    })
                    .collect::<syn::Result<_>>()?,
                PathArguments::Parenthesized(_) => return Err(unsupported()),
            };
            let name = segment.ident.to_string();
            Ok(match (name.as_str(), arguments.as_slice()) {
                ("bool", []) => Ty::Bool,
                ("i32", []) => Ty::I32,
                ("i64", []) => Ty::I64,
                ("f64", []) => Ty::F64,
                ("String", []) => Ty::String,
                ("Vec", [inner]) if is_u8(inner) => Ty::Bytes,
                ("Vec", [inner]) => Ty::Vec(Box::new(self::ty(inner)?)),
                ("Option", [inner]) => Ty::Option(Box::new(self::ty(inner)?)),
                ("HashMap", [key, value]) => {
                    if self::ty(key)? != Ty::String {
                        return Err(Error::new(key.span(), "plugin maps have `String` keys"));
                    }
                    Ty::Map(Box::new(self::ty(value)?))
                }
                (_, []) if name.chars().next().is_some_and(char::is_uppercase) => Ty::Named(name),
                _ => return Err(unsupported()),
            })
        }
        _ => Err(unsupported()),
    }
}

/// `snake_case` to `lowerCamelCase`.
pub fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for character in name.chars() {
        if character == '_' {
            upper = true;
        } else if upper {
            out.extend(character.to_uppercase());
            upper = false;
        } else {
            out.push(character);
        }
    }
    out
}

/// `snake_case` or `kebab-case` to `UpperCamelCase`.
pub fn pascal(name: &str) -> String {
    let camel = camel(&name.replace('-', "_"));
    let mut characters = camel.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

/// `UpperCamelCase` to `lowerCamelCase`.
pub fn lower_first(name: &str) -> String {
    let mut characters = name.chars();
    match characters.next() {
        Some(first) => first.to_lowercase().chain(characters).collect(),
        None => String::new(),
    }
}

/// Whether `ty` is `u8`.
fn is_u8(ty: &Type) -> bool {
    matches!(ty, Type::Path(path) if path.path.is_ident("u8"))
}
