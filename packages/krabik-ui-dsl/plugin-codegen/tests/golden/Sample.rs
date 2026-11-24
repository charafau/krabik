/// Everything the sample plugin offers.
pub mod api {
    use std::collections::HashMap;
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    /// A permission.
    pub enum Permission {
        /// The camera.
        Camera,
        Microphone,
    }
    impl ::krabik_ui_dsl::plugin::NativeValue for Permission {
        #[cfg(target_os = "android")]
        fn java_type() -> ::std::string::String {
            "Ldev/example/sample/Permission;".to_owned()
        }
        #[cfg(target_os = "android")]
        fn to_java_object<'local>(
            &self,
            env: &mut ::krabik_ui_dsl::plugin::__private::android::jni::Env<'local>,
        ) -> ::krabik_ui_dsl::plugin::__private::android::jni::errors::Result<
            ::krabik_ui_dsl::plugin::__private::android::jni::objects::JObject<'local>,
        > {
            let variant = match self {
                Self::Camera => "Camera",
                Self::Microphone => "Microphone",
            };
            ::krabik_ui_dsl::plugin::__private::android::enum_constant(
                env,
                "dev/example/sample/Permission",
                variant,
            )
        }
        #[cfg(target_os = "android")]
        fn from_java_object(
            env: &mut ::krabik_ui_dsl::plugin::__private::android::jni::Env<'_>,
            object: &::krabik_ui_dsl::plugin::__private::android::jni::objects::JObject<
                '_,
            >,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            let index = ::krabik_ui_dsl::plugin::__private::android::ordinal(
                env,
                object,
            )?;
            match index {
                0 => ::std::result::Result::Ok(Self::Camera),
                1 => ::std::result::Result::Ok(Self::Microphone),
                other => {
                    ::std::result::Result::Err(
                        ::krabik_ui_dsl::plugin::PluginError::Decode(
                            ::std::format!("{} has no variant {other}", "Permission"),
                        ),
                    )
                }
            }
        }
        #[cfg(target_os = "ios")]
        type Objc = i32;
        #[cfg(target_os = "ios")]
        fn to_objc(&self, _keep: &mut ::krabik_ui_dsl::plugin::__private::Keep) -> i32 {
            match self {
                Self::Camera => 0,
                Self::Microphone => 1,
            }
        }
        #[cfg(target_os = "ios")]
        fn from_objc(
            index: i32,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            match index {
                0 => ::std::result::Result::Ok(Self::Camera),
                1 => ::std::result::Result::Ok(Self::Microphone),
                other => {
                    ::std::result::Result::Err(
                        ::krabik_ui_dsl::plugin::PluginError::Decode(
                            ::std::format!("{} has no variant {other}", "Permission"),
                        ),
                    )
                }
            }
        }
        #[cfg(target_os = "ios")]
        fn to_objc_object(
            &self,
        ) -> ::std::option::Option<
            ::krabik_ui_dsl::plugin::__private::ios::objc2::rc::Retained<
                ::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject,
            >,
        > {
            let index: i32 = match self {
                Self::Camera => 0,
                Self::Microphone => 1,
            };
            ::krabik_ui_dsl::plugin::NativeValue::to_objc_object(&index)
        }
        #[cfg(target_os = "ios")]
        fn from_objc_object(
            value: ::std::option::Option<
                &::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject,
            >,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            let index = <i32 as ::krabik_ui_dsl::plugin::NativeValue>::from_objc_object(
                value,
            )?;
            match index {
                0 => ::std::result::Result::Ok(Self::Camera),
                1 => ::std::result::Result::Ok(Self::Microphone),
                other => {
                    ::std::result::Result::Err(
                        ::krabik_ui_dsl::plugin::PluginError::Decode(
                            ::std::format!("{} has no variant {other}", "Permission"),
                        ),
                    )
                }
            }
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        fn to_host(&self) -> ::krabik_ui_dsl::plugin::__private::HostValue {
            ::krabik_ui_dsl::plugin::__private::HostValue::Variant(
                match self {
                    Self::Camera => 0,
                    Self::Microphone => 1,
                },
            )
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        fn from_host(
            value: &::krabik_ui_dsl::plugin::__private::HostValue,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            let index = value.variant()?;
            match index {
                0 => ::std::result::Result::Ok(Self::Camera),
                1 => ::std::result::Result::Ok(Self::Microphone),
                other => {
                    ::std::result::Result::Err(
                        ::krabik_ui_dsl::plugin::PluginError::Decode(
                            ::std::format!("{} has no variant {other}", "Permission"),
                        ),
                    )
                }
            }
        }
    }
    #[derive(Clone, Debug, PartialEq)]
    /// One place.
    pub struct Place {
        pub name: String,
        /// Metres above the sea, when known.
        pub altitude: Option<f64>,
        pub tags: Vec<String>,
        pub scores: HashMap<String, i64>,
        pub visited: bool,
        pub rank: i32,
        pub nearby: Vec<Option<Permission>>,
        pub photo: Option<Vec<u8>>,
    }
    impl ::krabik_ui_dsl::plugin::NativeValue for Place {
        #[cfg(target_os = "android")]
        fn java_type() -> ::std::string::String {
            "Ldev/example/sample/Place;".to_owned()
        }
        #[cfg(target_os = "android")]
        fn to_java_object<'local>(
            &self,
            env: &mut ::krabik_ui_dsl::plugin::__private::android::jni::Env<'local>,
        ) -> ::krabik_ui_dsl::plugin::__private::android::jni::errors::Result<
            ::krabik_ui_dsl::plugin::__private::android::jni::objects::JObject<'local>,
        > {
            let args = [
                (
                    <String as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.name, env)?,
                ),
                (
                    <Option<f64> as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.altitude, env)?,
                ),
                (
                    <Vec<String> as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.tags, env)?,
                ),
                (
                    <HashMap<
                        String,
                        i64,
                    > as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.scores, env)?,
                ),
                (
                    <bool as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.visited, env)?,
                ),
                (
                    <i32 as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.rank, env)?,
                ),
                (
                    <Vec<
                        Option<Permission>,
                    > as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.nearby, env)?,
                ),
                (
                    <Option<
                        Vec<u8>,
                    > as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.photo, env)?,
                ),
            ];
            ::krabik_ui_dsl::plugin::__private::android::construct(
                env,
                "dev/example/sample/Place",
                &args,
            )
        }
        #[cfg(target_os = "android")]
        fn from_java_object(
            env: &mut ::krabik_ui_dsl::plugin::__private::android::jni::Env<'_>,
            object: &::krabik_ui_dsl::plugin::__private::android::jni::objects::JObject<
                '_,
            >,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            ::std::result::Result::Ok(Self {
                name: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "name",
                )?,
                altitude: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "altitude",
                )?,
                tags: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "tags",
                )?,
                scores: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "scores",
                )?,
                visited: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "visited",
                )?,
                rank: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "rank",
                )?,
                nearby: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "nearby",
                )?,
                photo: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "photo",
                )?,
            })
        }
        #[cfg(target_os = "ios")]
        type Objc = *mut ::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject;
        #[cfg(target_os = "ios")]
        fn to_objc(
            &self,
            keep: &mut ::krabik_ui_dsl::plugin::__private::Keep,
        ) -> Self::Objc {
            ::krabik_ui_dsl::plugin::__private::ios::object_arg(self, keep)
        }
        #[cfg(target_os = "ios")]
        fn from_objc(
            value: Self::Objc,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            ::krabik_ui_dsl::plugin::__private::ios::object_from_arg(value)
        }
        #[cfg(target_os = "ios")]
        fn to_objc_object(
            &self,
        ) -> ::std::option::Option<
            ::krabik_ui_dsl::plugin::__private::ios::objc2::rc::Retained<
                ::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject,
            >,
        > {
            let object = ::krabik_ui_dsl::plugin::__private::ios::new_object(
                ::krabik_ui_dsl::plugin::__private::cstr(b"KrabikSample_PlaceBox\0"),
            )?;
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setName:\0"),
                &self.name,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setAltitude:\0"),
                &self.altitude,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setTags:\0"),
                &self.tags,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setScores:\0"),
                &self.scores,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setVisited:\0"),
                &self.visited,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setRank:\0"),
                &self.rank,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setNearby:\0"),
                &self.nearby,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setPhoto:\0"),
                &self.photo,
            );
            ::std::option::Option::Some(object)
        }
        #[cfg(target_os = "ios")]
        fn from_objc_object(
            value: ::std::option::Option<
                &::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject,
            >,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            let object = ::krabik_ui_dsl::plugin::__private::ios::required(
                value,
                "Place",
            )?;
            ::std::result::Result::Ok(Self {
                name: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"name\0"),
                )?,
                altitude: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"altitude\0"),
                )?,
                tags: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"tags\0"),
                )?,
                scores: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"scores\0"),
                )?,
                visited: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"visited\0"),
                )?,
                rank: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"rank\0"),
                )?,
                nearby: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"nearby\0"),
                )?,
                photo: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"photo\0"),
                )?,
            })
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        fn to_host(&self) -> ::krabik_ui_dsl::plugin::__private::HostValue {
            ::krabik_ui_dsl::plugin::__private::HostValue::Record(
                ::std::collections::BTreeMap::from([
                    (
                        "name".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.name),
                    ),
                    (
                        "altitude".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.altitude),
                    ),
                    (
                        "tags".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.tags),
                    ),
                    (
                        "scores".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.scores),
                    ),
                    (
                        "visited".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.visited),
                    ),
                    (
                        "rank".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.rank),
                    ),
                    (
                        "nearby".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.nearby),
                    ),
                    (
                        "photo".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.photo),
                    ),
                ]),
            )
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        fn from_host(
            value: &::krabik_ui_dsl::plugin::__private::HostValue,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            ::std::result::Result::Ok(Self {
                name: value.field("name")?,
                altitude: value.field("altitude")?,
                tags: value.field("tags")?,
                scores: value.field("scores")?,
                visited: value.field("visited")?,
                rank: value.field("rank")?,
                nearby: value.field("nearby")?,
                photo: value.field("photo")?,
            })
        }
    }
    /// Calls into the sample.
    pub struct Sample;
    impl Sample {
        /// The channel this API's calls travel on.
        pub const CHANNEL: &'static str = "dev.example.sample.Sample";
        /// Asks for a permission.
        #[allow(clippy::too_many_arguments)]
        pub fn request<M: Send + 'static>(
            permission: Permission,
            message: impl FnOnce(
                ::std::result::Result<bool, ::krabik_ui_dsl::plugin::PluginError>,
            ) -> M + Send + 'static,
        ) -> ::krabik_ui_dsl::command::Command<M> {
            static TARGET: ::krabik_ui_dsl::plugin::__private::Target = ::krabik_ui_dsl::plugin::__private::Target {
                channel: "dev.example.sample.Sample",
                method: "request",
                java_class: "dev/example/sample/SampleBridge",
                java_method: "request",
                objc_class: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"KrabikSample_SampleBridge\0",
                ),
                selector: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"request:permission:reply:\0",
                ),
            };
            ::krabik_ui_dsl::plugin::__private::call(&TARGET, (permission,), message)
        }
        #[allow(clippy::too_many_arguments)]
        pub fn places<M: Send + 'static>(
            limit: i32,
            near: Option<Place>,
            message: impl FnOnce(
                ::std::result::Result<Vec<Place>, ::krabik_ui_dsl::plugin::PluginError>,
            ) -> M + Send + 'static,
        ) -> ::krabik_ui_dsl::command::Command<M> {
            static TARGET: ::krabik_ui_dsl::plugin::__private::Target = ::krabik_ui_dsl::plugin::__private::Target {
                channel: "dev.example.sample.Sample",
                method: "places",
                java_class: "dev/example/sample/SampleBridge",
                java_method: "places",
                objc_class: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"KrabikSample_SampleBridge\0",
                ),
                selector: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"places:limit:near:reply:\0",
                ),
            };
            ::krabik_ui_dsl::plugin::__private::call(&TARGET, (limit, near), message)
        }
        #[allow(clippy::too_many_arguments)]
        pub fn forget<M: Send + 'static>(
            message: impl FnOnce(
                ::std::result::Result<(), ::krabik_ui_dsl::plugin::PluginError>,
            ) -> M + Send + 'static,
        ) -> ::krabik_ui_dsl::command::Command<M> {
            static TARGET: ::krabik_ui_dsl::plugin::__private::Target = ::krabik_ui_dsl::plugin::__private::Target {
                channel: "dev.example.sample.Sample",
                method: "forget",
                java_class: "dev/example/sample/SampleBridge",
                java_method: "forget",
                objc_class: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"KrabikSample_SampleBridge\0",
                ),
                selector: ::krabik_ui_dsl::plugin::__private::cstr(b"forget:reply:\0"),
            };
            ::krabik_ui_dsl::plugin::__private::call(&TARGET, (), message)
        }
        /// Every place the device passes.
        ///
        /// A stream: the application returns this from `subscriptions`
        /// and receives a message for every value. `key` tells it
        /// apart from the application's other subscriptions.
        #[allow(clippy::too_many_arguments)]
        pub fn passing<M: Send + 'static>(
            key: impl Into<String>,
            every_metres: f64,
            message: impl Fn(
                ::std::result::Result<Place, ::krabik_ui_dsl::plugin::PluginError>,
            ) -> M + Send + Sync + 'static,
        ) -> ::krabik_ui_dsl::command::Subscription<M> {
            static TARGET: ::krabik_ui_dsl::plugin::__private::Target = ::krabik_ui_dsl::plugin::__private::Target {
                channel: "dev.example.sample.Sample",
                method: "passing",
                java_class: "dev/example/sample/SampleBridge",
                java_method: "passing",
                objc_class: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"KrabikSample_SampleBridge\0",
                ),
                selector: ::krabik_ui_dsl::plugin::__private::cstr(
                    b"passing:everyMetres:events:\0",
                ),
            };
            ::krabik_ui_dsl::plugin::__private::stream(
                key,
                &TARGET,
                (every_metres,),
                message,
            )
        }
    }
    ///What Rust tells a [`Rating`] view.
    #[derive(Clone, Debug, PartialEq)]
    pub struct RatingProps {
        pub value: f64,
        pub max: i32,
    }
    impl ::krabik_ui_dsl::plugin::NativeValue for RatingProps {
        #[cfg(target_os = "android")]
        fn java_type() -> ::std::string::String {
            "Ldev/example/sample/RatingProps;".to_owned()
        }
        #[cfg(target_os = "android")]
        fn to_java_object<'local>(
            &self,
            env: &mut ::krabik_ui_dsl::plugin::__private::android::jni::Env<'local>,
        ) -> ::krabik_ui_dsl::plugin::__private::android::jni::errors::Result<
            ::krabik_ui_dsl::plugin::__private::android::jni::objects::JObject<'local>,
        > {
            let args = [
                (
                    <f64 as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.value, env)?,
                ),
                (
                    <i32 as ::krabik_ui_dsl::plugin::NativeValue>::java_type(),
                    ::krabik_ui_dsl::plugin::NativeValue::to_java(&self.max, env)?,
                ),
            ];
            ::krabik_ui_dsl::plugin::__private::android::construct(
                env,
                "dev/example/sample/RatingProps",
                &args,
            )
        }
        #[cfg(target_os = "android")]
        fn from_java_object(
            env: &mut ::krabik_ui_dsl::plugin::__private::android::jni::Env<'_>,
            object: &::krabik_ui_dsl::plugin::__private::android::jni::objects::JObject<
                '_,
            >,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            ::std::result::Result::Ok(Self {
                value: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "value",
                )?,
                max: ::krabik_ui_dsl::plugin::__private::android::field(
                    env,
                    object,
                    "max",
                )?,
            })
        }
        #[cfg(target_os = "ios")]
        type Objc = *mut ::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject;
        #[cfg(target_os = "ios")]
        fn to_objc(
            &self,
            keep: &mut ::krabik_ui_dsl::plugin::__private::Keep,
        ) -> Self::Objc {
            ::krabik_ui_dsl::plugin::__private::ios::object_arg(self, keep)
        }
        #[cfg(target_os = "ios")]
        fn from_objc(
            value: Self::Objc,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            ::krabik_ui_dsl::plugin::__private::ios::object_from_arg(value)
        }
        #[cfg(target_os = "ios")]
        fn to_objc_object(
            &self,
        ) -> ::std::option::Option<
            ::krabik_ui_dsl::plugin::__private::ios::objc2::rc::Retained<
                ::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject,
            >,
        > {
            let object = ::krabik_ui_dsl::plugin::__private::ios::new_object(
                ::krabik_ui_dsl::plugin::__private::cstr(
                    b"KrabikSample_RatingPropsBox\0",
                ),
            )?;
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setValue:\0"),
                &self.value,
            );
            ::krabik_ui_dsl::plugin::__private::ios::set(
                &object,
                ::krabik_ui_dsl::plugin::__private::cstr(b"setMax:\0"),
                &self.max,
            );
            ::std::option::Option::Some(object)
        }
        #[cfg(target_os = "ios")]
        fn from_objc_object(
            value: ::std::option::Option<
                &::krabik_ui_dsl::plugin::__private::ios::objc2::runtime::AnyObject,
            >,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            let object = ::krabik_ui_dsl::plugin::__private::ios::required(
                value,
                "RatingProps",
            )?;
            ::std::result::Result::Ok(Self {
                value: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"value\0"),
                )?,
                max: ::krabik_ui_dsl::plugin::__private::ios::get(
                    object,
                    ::krabik_ui_dsl::plugin::__private::cstr(b"max\0"),
                )?,
            })
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        fn to_host(&self) -> ::krabik_ui_dsl::plugin::__private::HostValue {
            ::krabik_ui_dsl::plugin::__private::HostValue::Record(
                ::std::collections::BTreeMap::from([
                    (
                        "value".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.value),
                    ),
                    (
                        "max".to_owned(),
                        ::krabik_ui_dsl::plugin::NativeValue::to_host(&self.max),
                    ),
                ]),
            )
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        fn from_host(
            value: &::krabik_ui_dsl::plugin::__private::HostValue,
        ) -> ::std::result::Result<Self, ::krabik_ui_dsl::plugin::PluginError> {
            ::std::result::Result::Ok(Self {
                value: value.field("value")?,
                max: value.field("max")?,
            })
        }
    }
    /// Stars.
    pub struct Rating<M = ()>(
        ::krabik_ui_dsl::ui::RawWidget,
        ::krabik_ui_dsl::plugin::__private::ViewEvents<M>,
        RatingProps,
    );
    impl<M> Rating<M> {
        /// The name this view is registered under on both platforms.
        pub const NAME: &'static str = "dev.example.sample.Rating";
        ///Creates the view with its required properties.
        pub fn new(value: f64) -> Self {
            Self(
                ::krabik_ui_dsl::plugin::__private::view("dev.example.sample.Rating"),
                ::std::default::Default::default(),
                RatingProps {
                    value,
                    max: ::std::default::Default::default(),
                },
            )
        }
        pub fn max(mut self, max: i32) -> Self {
            self.2.max = max;
            self
        }
        /// The user picked a value.
        pub fn on_changed(
            mut self,
            message: impl Fn(f64) -> M + Send + Sync + 'static,
        ) -> Self {
            self.1.on("changed", message);
            self
        }
        pub fn on_cleared(mut self, message: M) -> Self
        where
            M: Clone + Send + Sync + 'static,
        {
            self.1.on("cleared", move |()| message.clone());
            self
        }
    }
    impl<M: 'static> ::std::convert::From<Rating<M>> for ::krabik_ui_dsl::ui::Widget<M> {
        fn from(view: Rating<M>) -> Self {
            ::krabik_ui_dsl::plugin::__private::finish_view(view.0, view.2, view.1)
        }
    }
    ::krabik_ui_dsl::__style_builder!(Rating);
}
