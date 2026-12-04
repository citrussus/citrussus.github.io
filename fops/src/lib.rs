//! Minimal SSG Framework
//!
//! ```rust
//! use fops::prelude::*;
//!
//! let homepage = [
//!     h1().c("Hello world!"),
//! ];
//!
//! Router::new()
//!     .route("/", homepage)
//!     .generate("target/site/")
//!     .unwrap();
//! ```
//!
//! Fox's Overengineered Personal Site

pub mod component;
pub mod element;
pub mod refresh;
pub mod render;
pub mod router;
pub mod shorthands;
pub mod tag;

pub mod prelude {
    pub use crate::component::Component;
    pub use crate::element::Element;
    pub use crate::refresh::refresh_script;
    pub use crate::router::Router;
    pub use crate::shorthands::*;
}
