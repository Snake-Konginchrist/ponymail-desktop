//! MCP 和命令行共用的只读入口。两者能做的事情由这里统一限定，
//! 模块内没有发件、移动、删除和标记的调用。

pub(crate) mod permissions;
mod source;
mod types;

pub use source::Source;
pub use types::*;
