pub mod buffer;
pub mod cursor;
pub mod edit;
pub mod search;

pub use buffer::{Position, TextBuffer};
pub use cursor::{Cursor, Selection};
pub use edit::{EditOp, UndoStack};
pub use search::{SearchMatch, SearchOptions, find_in_buffer, replace_all};
