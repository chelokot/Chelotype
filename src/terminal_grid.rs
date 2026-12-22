use crate::render::LinePaint;
use crate::terminal_palette::{TerminalRgb, default_terminal_palette};
use serde::Serialize;
use std::borrow::Cow;
use std::ops::Deref;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerminalCell {
    pub text: Cow<'static, str>,
    pub fg: Option<TerminalRgb>,
    pub bg: Option<TerminalRgb>,
    pub bold: bool,
    pub italic: bool,
    pub underline: Option<UnderlineStyle>,
    pub underline_color: Option<TerminalRgb>,
    pub inverse: bool,
    pub strikeout: bool,
    pub overline: bool,
    pub wide: bool,
    pub wide_spacer: bool,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum UnderlineStyle {
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

impl TerminalCell {
    pub fn is_blank(&self) -> bool {
        *self == Self::blank()
    }

    pub fn blank() -> Self {
        Self {
            text: Cow::Borrowed(" "),
            fg: None,
            bg: None,
            bold: false,
            italic: false,
            underline: None,
            underline_color: None,
            inverse: false,
            strikeout: false,
            overline: false,
            wide: false,
            wide_spacer: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TerminalSemanticContent {
    #[default]
    Output,
    Input,
    Prompt,
}

#[derive(Debug)]
struct LineData {
    cells: Vec<TerminalCell>,
    character_offsets: Option<Vec<usize>>,
    semantic_contents: Vec<TerminalSemanticContent>,
    paint: OnceLock<Arc<LinePaint>>,
}

#[derive(Clone, Debug)]
pub struct TerminalLine(Arc<LineData>);

impl TerminalLine {
    pub(crate) fn from_cells_with_semantics(
        cells: Vec<TerminalCell>,
        semantic_contents: Vec<TerminalSemanticContent>,
    ) -> Self {
        assert_eq!(cells.len(), semantic_contents.len());
        let visual_offsets = cells
            .iter()
            .all(|cell| !cell.wide_spacer && cell.text.len() == 1 && cell.text.is_ascii());
        let character_offsets = if visual_offsets {
            None
        } else {
            let mut offsets = Vec::with_capacity(cells.len() + 1);
            let mut offset = 0;
            offsets.push(offset);
            for cell in &cells {
                if !cell.wide_spacer {
                    offset += cell.text.chars().count();
                }
                offsets.push(offset);
            }
            Some(offsets)
        };
        Self(Arc::new(LineData {
            cells,
            character_offsets,
            semantic_contents,
            paint: OnceLock::new(),
        }))
    }

    pub fn paint(&self) -> Arc<LinePaint> {
        self.0
            .paint
            .get_or_init(|| Arc::new(LinePaint::new(self, 0, None)))
            .clone()
    }

    pub fn uses_visual_character_offsets(&self) -> bool {
        self.0.character_offsets.is_none()
    }

    pub fn semantic_content(&self, column: usize) -> TerminalSemanticContent {
        self.0
            .semantic_contents
            .get(column)
            .copied()
            .unwrap_or_default()
    }

    pub fn has_semantic_content(&self, semantic: TerminalSemanticContent) -> bool {
        self.0.semantic_contents.contains(&semantic)
    }

    pub fn character_offset(&self, column: usize) -> usize {
        self.0
            .character_offsets
            .as_ref()
            .map(|offsets| offsets[column.min(self.0.cells.len())])
            .unwrap_or_else(|| column.min(self.0.cells.len()))
    }
}

impl From<Vec<TerminalCell>> for TerminalLine {
    fn from(cells: Vec<TerminalCell>) -> Self {
        let semantic_contents = vec![TerminalSemanticContent::Output; cells.len()];
        Self::from_cells_with_semantics(cells, semantic_contents)
    }
}

impl FromIterator<TerminalCell> for TerminalLine {
    fn from_iter<Cells: IntoIterator<Item = TerminalCell>>(cells: Cells) -> Self {
        cells.into_iter().collect::<Vec<_>>().into()
    }
}

impl Deref for TerminalLine {
    type Target = [TerminalCell];

    fn deref(&self) -> &Self::Target {
        &self.0.cells
    }
}

impl AsRef<[TerminalCell]> for TerminalLine {
    fn as_ref(&self) -> &[TerminalCell] {
        self
    }
}

impl PartialEq for TerminalLine {
    fn eq(&self, other: &Self) -> bool {
        self.0.cells == other.0.cells && self.0.semantic_contents == other.0.semantic_contents
    }
}

impl Eq for TerminalLine {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerminalColors {
    pub foreground: String,
    pub background: String,
    pub cursor: Option<String>,
}

impl Default for TerminalColors {
    fn default() -> Self {
        let palette = default_terminal_palette();
        Self {
            foreground: palette.foreground.to_string(),
            background: palette.background.to_string(),
            cursor: Some(palette.cursor.to_string()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TerminalLineMetadata {
    pub wrapped: bool,
    pub wrap_continuation: bool,
    pub semantic_prompt: TerminalSemanticPrompt,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TerminalSemanticPrompt {
    #[default]
    None,
    Prompt,
    Continuation,
}

#[derive(Clone)]
pub struct TerminalContent {
    pub lines: Vec<TerminalLine>,
    pub line_metadata: Vec<TerminalLineMetadata>,
    pub cursor_line: i32,
    pub cursor_col: i32,
    pub cursor_visible: bool,
    pub display_offset: usize,
    pub viewport_top: usize,
    pub colors: TerminalColors,
    pub mouse: MouseMode,
}

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq, Serialize)]
pub struct MouseMode {
    pub click: bool,
    pub drag: bool,
    pub motion: bool,
    pub sgr: bool,
    pub utf8: bool,
}

impl MouseMode {
    pub fn sends_press_release(self) -> bool {
        self.click || self.drag || self.motion
    }

    pub fn sends_drag(self) -> bool {
        self.drag || self.motion
    }
}
