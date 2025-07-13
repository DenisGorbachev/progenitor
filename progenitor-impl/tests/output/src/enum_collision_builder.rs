#[allow(unused_imports)]
use progenitor_client::{encode_path, ClientHooks, OperationInfo, RequestBuilderExt};
#[allow(unused_imports)]
pub use progenitor_client::{ByteStream, ClientInfo, Error, ResponseValue};
/// Types used as operation parameters and responses.
#[allow(clippy::all)]
pub mod types {
    /// Error types.
    pub mod error {
        /// Error from a `TryFrom` or `FromStr` implementation.
        pub struct ConversionError(::std::borrow::Cow<'static, str>);
        impl ::std::error::Error for ConversionError {}
        impl ::std::fmt::Display for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::std::fmt::Debug for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Debug::fmt(&self.0, f)
            }
        }

        impl From<&'static str> for ConversionError {
            fn from(value: &'static str) -> Self {
                Self(value.into())
            }
        }

        impl From<String> for ConversionError {
            fn from(value: String) -> Self {
                Self(value.into())
            }
        }
    }

    ///Metadata about a page.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Metadata about a page.",
    ///  "type": "object",
    ///  "required": [
    ///    "browserLink",
    ///    "children",
    ///    "contentType",
    ///    "href",
    ///    "id",
    ///    "isEffectivelyHidden",
    ///    "isHidden",
    ///    "name",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "ID of the page.",
    ///      "examples": [
    ///        "canvas-IjkLmnO"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "type": {
    ///      "description": "The type of this resource.",
    ///      "type": "string",
    ///      "enum": [
    ///        "page"
    ///      ],
    ///      "x-tsType": "Type.Page"
    ///    }
    ///  },
    ///  "additionalProperties": false,
    ///  "x-schema-name": "Page"
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, schemars :: JsonSchema,
    )]
    #[serde(deny_unknown_fields)]
    pub struct Page {
        #[serde(rename = "browserLink")]
        pub browser_link: ::serde_json::Value,
        pub children: ::serde_json::Value,
        #[serde(rename = "contentType")]
        pub content_type: ::serde_json::Value,
        pub href: ::serde_json::Value,
        ///ID of the page.
        pub id: ::std::string::String,
        #[serde(rename = "isEffectivelyHidden")]
        pub is_effectively_hidden: ::serde_json::Value,
        #[serde(rename = "isHidden")]
        pub is_hidden: ::serde_json::Value,
        pub name: ::serde_json::Value,
        ///The type of this resource.
        #[serde(rename = "type")]
        pub type_: PageType,
    }

    impl ::std::convert::From<&Page> for Page {
        fn from(value: &Page) -> Self {
            value.clone()
        }
    }

    impl Page {
        pub fn builder() -> builder::Page {
            Default::default()
        }
    }

    ///The type of a page in a doc.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The type of a page in a doc.",
    ///  "type": "string",
    ///  "enum": [
    ///    "canvas",
    ///    "embed",
    ///    "syncPage"
    ///  ],
    ///  "x-schema-name": "PageType",
    ///  "x-tsEnumNames": [
    ///    "Canvas",
    ///    "Embed",
    ///    "SyncPage"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
        schemars :: JsonSchema,
    )]
    pub enum PageType {
        #[serde(rename = "canvas")]
        Canvas,
        #[serde(rename = "embed")]
        Embed,
        #[serde(rename = "syncPage")]
        SyncPage,
    }

    impl ::std::convert::From<&Self> for PageType {
        fn from(value: &PageType) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for PageType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Canvas => write!(f, "canvas"),
                Self::Embed => write!(f, "embed"),
                Self::SyncPage => write!(f, "syncPage"),
            }
        }
    }

    impl ::std::str::FromStr for PageType {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "canvas" => Ok(Self::Canvas),
                "embed" => Ok(Self::Embed),
                "syncPage" => Ok(Self::SyncPage),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PageType {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PageType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PageType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///The type of this resource.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The type of this resource.",
    ///  "type": "string",
    ///  "enum": [
    ///    "page"
    ///  ],
    ///  "x-tsType": "Type.Page"
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
        schemars :: JsonSchema,
    )]
    pub enum PageType {
        #[serde(rename = "page")]
        Page,
    }

    impl ::std::convert::From<&Self> for PageType {
        fn from(value: &PageType) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for PageType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Page => write!(f, "page"),
            }
        }
    }

    impl ::std::str::FromStr for PageType {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "page" => Ok(Self::Page),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PageType {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PageType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PageType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    /// Types for composing complex structures.
    pub mod builder {
        #[derive(Clone, Debug)]
        pub struct Page {
            browser_link: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            children: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            content_type: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            href: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            is_effectively_hidden:
                ::std::result::Result<::serde_json::Value, ::std::string::String>,
            is_hidden: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            name: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            type_: ::std::result::Result<super::PageType, ::std::string::String>,
        }

        impl ::std::default::Default for Page {
            fn default() -> Self {
                Self {
                    browser_link: Err("no value supplied for browser_link".to_string()),
                    children: Err("no value supplied for children".to_string()),
                    content_type: Err("no value supplied for content_type".to_string()),
                    href: Err("no value supplied for href".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    is_effectively_hidden: Err(
                        "no value supplied for is_effectively_hidden".to_string()
                    ),
                    is_hidden: Err("no value supplied for is_hidden".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl Page {
            pub fn browser_link<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.browser_link = value.try_into().map_err(|e| {
                    format!("error converting supplied value for browser_link: {}", e)
                });
                self
            }
            pub fn children<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.children = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for children: {}", e));
                self
            }
            pub fn content_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.content_type = value.try_into().map_err(|e| {
                    format!("error converting supplied value for content_type: {}", e)
                });
                self
            }
            pub fn href<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.href = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for href: {}", e));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {}", e));
                self
            }
            pub fn is_effectively_hidden<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.is_effectively_hidden = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for is_effectively_hidden: {}",
                        e
                    )
                });
                self
            }
            pub fn is_hidden<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.is_hidden = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_hidden: {}", e));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {}", e));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::PageType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {}", e));
                self
            }
        }

        impl ::std::convert::TryFrom<Page> for super::Page {
            type Error = super::error::ConversionError;
            fn try_from(value: Page) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    browser_link: value.browser_link?,
                    children: value.children?,
                    content_type: value.content_type?,
                    href: value.href?,
                    id: value.id?,
                    is_effectively_hidden: value.is_effectively_hidden?,
                    is_hidden: value.is_hidden?,
                    name: value.name?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::Page> for Page {
            fn from(value: super::Page) -> Self {
                Self {
                    browser_link: Ok(value.browser_link),
                    children: Ok(value.children),
                    content_type: Ok(value.content_type),
                    href: Ok(value.href),
                    id: Ok(value.id),
                    is_effectively_hidden: Ok(value.is_effectively_hidden),
                    is_hidden: Ok(value.is_hidden),
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
///Client for Enum name collision test
///
///Minimal API for testing collision of enum names in generated code
///
///Version: v1
pub struct Client {
    pub(crate) baseurl: String,
    pub(crate) client: reqwest::Client,
}

impl Client {
    /// Create a new client.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new(baseurl: &str) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let client = {
            let dur = std::time::Duration::from_secs(15);
            reqwest::ClientBuilder::new()
                .connect_timeout(dur)
                .timeout(dur)
        };
        #[cfg(target_arch = "wasm32")]
        let client = reqwest::ClientBuilder::new();
        Self::new_with_client(baseurl, client.build().unwrap())
    }

    /// Construct a new client with an existing `reqwest::Client`,
    /// allowing more control over its configuration.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new_with_client(baseurl: &str, client: reqwest::Client) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            client,
        }
    }
}

impl ClientInfo<()> for Client {
    fn api_version() -> &'static str {
        "v1"
    }

    fn baseurl(&self) -> &str {
        self.baseurl.as_str()
    }

    fn client(&self) -> &reqwest::Client {
        &self.client
    }

    fn inner(&self) -> &() {
        &()
    }
}

impl ClientHooks<()> for &Client {}
impl Client {}
/// Types for composing operation parameters.
#[allow(clippy::all)]
pub mod builder {
    use super::types;
    #[allow(unused_imports)]
    use super::{
        encode_path, ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
        ResponseValue,
    };
}

/// Items consumers will typically use such as the Client.
pub mod prelude {
    pub use self::super::Client;
}
