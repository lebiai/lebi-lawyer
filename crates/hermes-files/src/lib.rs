//! hermes-files: Workspace file management.
//!
//! Provides file listing, search, copy, move, rename, delete, mkdir, and preview
//! within a configured workspace root boundary. All file access is validated
//! against the workspace root to prevent path traversal.

pub mod entry;
pub mod error;
pub mod ops;
pub mod preview;
pub mod search;

pub use entry::{FileEntry, TreeNode};
pub use error::FileError;
pub use ops::{copy, delete, info, list, mkdir, rename, tree};
pub use preview::{preview, FilePreview, PreviewType};
pub use search::{search, MatchType, SearchResult};
