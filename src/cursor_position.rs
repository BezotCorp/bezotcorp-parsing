#[derive(Clone, Copy, Debug)]
pub struct CursorPosition {
    pub(crate) pos: usize,
    pub(crate) line: usize,
    pub(crate) column: usize,
}
