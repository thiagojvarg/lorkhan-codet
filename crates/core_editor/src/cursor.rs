use crate::buffer::Position;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {
    pub anchor: Position,
    pub head: Position,
}

impl Selection {
    pub fn point(pos: Position) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    pub fn start(&self) -> Position {
        if (self.anchor.line, self.anchor.col) <= (self.head.line, self.head.col) {
            self.anchor
        } else {
            self.head
        }
    }

    pub fn end(&self) -> Position {
        if (self.anchor.line, self.anchor.col) <= (self.head.line, self.head.col) {
            self.head
        } else {
            self.anchor
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub pos: Position,
    pub desired_col: usize,
}

impl Cursor {
    pub fn new(pos: Position) -> Self {
        Self {
            pos,
            desired_col: pos.col,
        }
    }
}
