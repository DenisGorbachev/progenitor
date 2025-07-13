#![allow(elided_named_lifetimes)]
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
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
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
#[allow(clippy::all)]
#[allow(elided_named_lifetimes)]
impl Client {}
/// Items consumers will typically use such as the Client.
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::Client;
}
