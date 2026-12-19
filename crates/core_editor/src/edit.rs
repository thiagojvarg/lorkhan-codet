use crate::buffer::Position;

#[derive(Debug, Clone)]
pub struct EditOp {
    pub start: usize,     // char index
    pub deleted: String,  // text removed
    pub inserted: String, // text inserted
    pub cursor_before: Position,
    pub cursor_after: Position,
}

impl EditOp {
    pub fn inverse(&self) -> Self {
        Self {
            start: self.start,
            deleted: self.inserted.clone(),
            inserted: self.deleted.clone(),
            cursor_before: self.cursor_after,
            cursor_after: self.cursor_before,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct UndoStack {
    undo: Vec<EditOp>,
    redo: Vec<EditOp>,
}

impl UndoStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, op: EditOp) {
        self.undo.push(op);
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> Option<EditOp> {
        let op = self.undo.pop()?;
        let inv = op.inverse();
        self.redo.push(op);
        Some(inv)
    }

    pub fn redo(&mut self) -> Option<EditOp> {
        let op = self.redo.pop()?;
        let inv = op.inverse();
        // when redoing, we apply original op; push original to undo
        self.undo.push(op);
        Some(inv.inverse()) // original
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::Position;

    #[test]
    fn undo_redo_roundtrip() {
        let mut s = UndoStack::new();
        let op = EditOp {
            start: 0,
            deleted: "".into(),
            inserted: "hi".into(),
            cursor_before: Position::zero(),
            cursor_after: Position::new(0, 2),
        };
        s.push(op.clone());
        let u = s.undo().unwrap();
        assert_eq!(u.deleted, "hi");
        assert_eq!(u.inserted, "");
        let r = s.redo().unwrap();
        assert_eq!(r.inserted, "hi");
    }
}
