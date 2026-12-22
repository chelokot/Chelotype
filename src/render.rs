use crate::backend::RenderableContentOwned;
use crate::cell_text::{is_wide_spacer, push_cell_text};
use crate::command_blocks::{CommandBlock, command_blocks};
use crate::links::Link;
use crate::selection::{GridPoint, SelectionRange};
use crate::terminal_grid::{TerminalCell, TerminalLine, TerminalSemanticPrompt, UnderlineStyle};
use crate::terminal_palette::TerminalRgb;
use serde::{Serialize, Serializer};
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::Arc;

const SELECTION_BACKGROUND: TerminalRgb = TerminalRgb::new(0x26, 0x4f, 0x78);

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RenderCursor {
    pub line: i32,
    pub column: i32,
    pub visible: bool,
    pub color: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RenderPreedit {
    pub text: String,
    pub cursor: usize,
    pub columns: usize,
    pub cursor_columns: usize,
    pub line: i32,
    pub column: i32,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum RenderRegion {
    History,
    Input,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RenderLine {
    pub row: usize,
    pub region: RenderRegion,
    #[serde(flatten, serialize_with = "serialize_paint")]
    pub paint: Arc<LinePaint>,
    pub markup: String,
    pub cells: Vec<RenderCell>,
}

fn serialize_paint<S: Serializer>(paint: &LinePaint, serializer: S) -> Result<S::Ok, S::Error> {
    paint.serialize(serializer)
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct LinePaint {
    pub text: String,
    pub runs: Vec<RenderRun>,
    #[serde(skip)]
    pub key: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RenderCell {
    pub column: usize,
    pub columns: usize,
    pub text: String,
    pub style: RenderStyle,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct RenderRun {
    pub start_column: usize,
    pub columns: usize,
    pub text: String,
    pub style: RenderStyle,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct RenderStyle {
    pub fg: Option<TerminalRgb>,
    pub bg: Option<TerminalRgb>,
    pub bold: bool,
    pub italic: bool,
    pub underline: Option<UnderlineStyle>,
    pub underline_color: Option<TerminalRgb>,
    pub strikeout: bool,
    pub overline: bool,
    pub selected: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RenderFrame {
    pub history_markup: String,
    pub input_markup: String,
    pub background: String,
    pub cursor: RenderCursor,
    pub preedit: Option<RenderPreedit>,
    pub link: Option<Link>,
    pub input_text: String,
    pub lines: Vec<RenderLine>,
    pub command_blocks: Vec<CommandBlock>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderOutput {
    pub history_markup: String,
    pub input_markup: String,
    pub cursor: RenderCursor,
    pub input_text: String,
}

pub struct Renderer;

impl Renderer {
    pub fn render(content: &RenderableContentOwned) -> RenderOutput {
        Self::render_with_selection(content, None)
    }

    pub fn render_with_selection(
        content: &RenderableContentOwned,
        selection: Option<SelectionRange>,
    ) -> RenderOutput {
        let mut history_markup = String::new();
        let mut input_markup = String::new();
        let mut input_text = String::new();
        let input_range = input_region_range(content);
        for (idx, line) in content.lines.iter().enumerate() {
            let markup = cells_to_markup(line, idx, selection);
            if input_range.contains(&idx) {
                if !input_markup.is_empty() {
                    input_markup.push('\n');
                }
                input_markup.push_str(&markup);
                if idx as i32 == content.cursor_line {
                    input_text = cells_to_text(line);
                }
            } else {
                history_markup.push_str(&markup);
                if idx + 1 != content.lines.len() {
                    history_markup.push('\n');
                }
            }
        }

        RenderOutput {
            history_markup,
            input_markup,
            cursor: RenderCursor {
                line: content.cursor_line,
                column: content.cursor_col,
                visible: content.cursor_visible,
                color: cursor_color(content),
            },
            input_text,
        }
    }

    pub fn render_frame_with_selection(
        content: &RenderableContentOwned,
        selection: Option<SelectionRange>,
    ) -> RenderFrame {
        Self::render_frame(content, selection, RenderFrameDetail::Full)
    }

    pub fn render_frame_for_paint(
        content: &RenderableContentOwned,
        selection: Option<SelectionRange>,
    ) -> RenderFrame {
        Self::render_frame(content, selection, RenderFrameDetail::Paint)
    }

    fn render_frame(
        content: &RenderableContentOwned,
        selection: Option<SelectionRange>,
        detail: RenderFrameDetail,
    ) -> RenderFrame {
        let mut history_markup = String::new();
        let mut input_markup = String::new();
        let mut input_text = String::new();
        let mut lines = Vec::with_capacity(content.lines.len());
        let input_range = input_region_range(content);
        for (idx, line) in content.lines.iter().enumerate() {
            let region = if input_range.contains(&idx) {
                RenderRegion::Input
            } else {
                RenderRegion::History
            };
            let rendered = RenderLine::new(line, idx, region, selection, detail);
            match region {
                RenderRegion::Input => {
                    detail.push_input_markup(&mut input_markup, &rendered.markup);
                    if idx as i32 == content.cursor_line {
                        input_text = rendered.text.clone();
                    }
                }
                RenderRegion::History => {
                    detail.push_history_markup(&mut history_markup, &rendered.markup, idx, content);
                }
            }
            lines.push(rendered);
        }

        RenderFrame {
            history_markup,
            input_markup,
            background: content.colors.background.clone(),
            cursor: RenderCursor {
                line: content.cursor_line,
                column: content.cursor_col,
                visible: content.cursor_visible,
                color: cursor_color(content),
            },
            preedit: None,
            link: None,
            input_text,
            lines,
            command_blocks: detail.command_blocks(content),
        }
    }
}

fn cursor_color(content: &RenderableContentOwned) -> String {
    content
        .colors
        .cursor
        .as_ref()
        .unwrap_or(&content.colors.foreground)
        .clone()
}

impl RenderLine {
    fn new(
        line: &TerminalLine,
        row: usize,
        region: RenderRegion,
        selection: Option<SelectionRange>,
        detail: RenderFrameDetail,
    ) -> Self {
        let selection = selection.filter(|range| (range.start.row..=range.end.row).contains(&row));
        let paint = match selection {
            None => line.paint(),
            Some(_) => Arc::new(LinePaint::new(line, row, selection)),
        };
        let (markup, cells) = if detail.full() {
            (
                cells_to_markup(line, row, selection),
                render_cells(line, row, selection),
            )
        } else {
            Default::default()
        };
        Self {
            row,
            region,
            paint,
            markup,
            cells,
        }
    }
}

impl Deref for RenderLine {
    type Target = LinePaint;

    fn deref(&self) -> &LinePaint {
        &self.paint
    }
}

impl LinePaint {
    pub fn new(cells: &[TerminalCell], row: usize, selection: Option<SelectionRange>) -> Self {
        let runs = cells_to_runs(cells, row, selection);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        runs.hash(&mut hasher);
        Self {
            text: cells_to_text(cells),
            runs,
            key: hasher.finish(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RenderFrameDetail {
    Full,
    Paint,
}

impl RenderFrameDetail {
    fn full(self) -> bool {
        self == Self::Full
    }

    fn push_input_markup(self, input_markup: &mut String, line_markup: &str) {
        if !self.full() {
            return;
        }
        if !input_markup.is_empty() {
            input_markup.push('\n');
        }
        input_markup.push_str(line_markup);
    }

    fn push_history_markup(
        self,
        history_markup: &mut String,
        line_markup: &str,
        row: usize,
        content: &RenderableContentOwned,
    ) {
        if !self.full() {
            return;
        }
        history_markup.push_str(line_markup);
        if row + 1 != content.lines.len() {
            history_markup.push('\n');
        }
    }

    fn command_blocks(self, content: &RenderableContentOwned) -> Vec<CommandBlock> {
        if self.full() {
            command_blocks(content)
        } else {
            Vec::new()
        }
    }
}

fn input_region_range(content: &RenderableContentOwned) -> std::ops::RangeInclusive<usize> {
    let cursor = content.cursor_line.max(0) as usize;
    let end = cursor.min(content.lines.len().saturating_sub(1));
    if let Some(range) = semantic_prompt_input_region(content, end) {
        return range;
    }
    let mut start = end;
    while start > 0 {
        let current = content
            .line_metadata
            .get(start)
            .copied()
            .unwrap_or_default();
        let previous = content
            .line_metadata
            .get(start - 1)
            .copied()
            .unwrap_or_default();
        if current.wrap_continuation || previous.wrapped {
            start -= 1;
        } else {
            break;
        }
    }
    start..=end
}

fn semantic_prompt_input_region(
    content: &RenderableContentOwned,
    end: usize,
) -> Option<std::ops::RangeInclusive<usize>> {
    let metadata = content.line_metadata.get(end).copied().unwrap_or_default();
    if metadata.semantic_prompt == TerminalSemanticPrompt::None {
        return None;
    }
    let mut start = end;
    while start > 0 {
        let current = content
            .line_metadata
            .get(start)
            .copied()
            .unwrap_or_default();
        let previous = content
            .line_metadata
            .get(start - 1)
            .copied()
            .unwrap_or_default();
        if current.semantic_prompt == TerminalSemanticPrompt::Continuation
            && matches!(
                previous.semantic_prompt,
                TerminalSemanticPrompt::Prompt | TerminalSemanticPrompt::Continuation
            )
        {
            start -= 1;
        } else {
            break;
        }
    }
    if content
        .line_metadata
        .get(start)
        .copied()
        .unwrap_or_default()
        .semantic_prompt
        == TerminalSemanticPrompt::Prompt
    {
        Some(start..=end)
    } else {
        None
    }
}

impl RenderStyle {
    fn from_cell(cell: &TerminalCell, selected: bool) -> Self {
        Self {
            fg: cell.fg,
            bg: if selected {
                Some(SELECTION_BACKGROUND)
            } else {
                cell.bg
            },
            bold: cell.bold,
            italic: cell.italic,
            underline: cell.underline,
            underline_color: cell.underline_color,
            strikeout: cell.strikeout,
            overline: cell.overline,
            selected,
        }
    }
}

fn style_open(style: &RenderStyle) -> String {
    let mut span = String::from("<span");
    if let Some(rgb) = &style.fg {
        span.push_str(&format!(" foreground=\"{}\"", rgb));
    }
    if let Some(bg) = &style.bg {
        span.push_str(&format!(" background=\"{}\"", bg));
    }
    if style.bold {
        span.push_str(" weight=\"bold\"");
    }
    if style.italic {
        span.push_str(" style=\"italic\"");
    }
    if style.underline.is_some() {
        span.push_str(" underline=\"single\"");
    }
    if style.strikeout {
        span.push_str(" strikethrough=\"true\"");
    }
    span.push('>');
    span
}

fn cells_to_markup(
    cells: &[TerminalCell],
    row: usize,
    selection: Option<SelectionRange>,
) -> String {
    let mut out = String::new();
    let cells = &cells[..significant_len(cells)];
    let mut idx = 0;
    while idx < cells.len() {
        let style = RenderStyle::from_cell(&cells[idx], is_selected(selection, row, idx));
        out.push_str(&style_open(&style));
        while idx < cells.len()
            && RenderStyle::from_cell(&cells[idx], is_selected(selection, row, idx)) == style
        {
            push_escaped_cell(&mut out, &cells[idx]);
            idx += 1;
        }
        out.push_str("</span>");
    }
    out
}

fn cells_to_runs(
    cells: &[TerminalCell],
    row: usize,
    selection: Option<SelectionRange>,
) -> Vec<RenderRun> {
    let cells = &cells[..significant_len(cells)];
    let mut runs = Vec::new();
    let mut idx = 0;
    while idx < cells.len() {
        let start = idx;
        let style = RenderStyle::from_cell(&cells[idx], is_selected(selection, row, idx));
        let mut text = String::new();
        while idx < cells.len()
            && (idx == start || shares_run(&cells[idx - 1], &cells[idx]))
            && RenderStyle::from_cell(&cells[idx], is_selected(selection, row, idx)) == style
        {
            push_cell_text(&mut text, &cells[idx]);
            idx += 1;
        }
        if !text.is_empty() {
            runs.push(RenderRun {
                start_column: start,
                columns: idx - start,
                text,
                style,
            });
        }
    }
    runs
}

fn shares_run(previous: &TerminalCell, cell: &TerminalCell) -> bool {
    is_wide_spacer(cell)
        || (previous.text.is_ascii() && cell.text.is_ascii() && !is_wide_spacer(previous))
        || previous.text == cell.text
}

fn render_cells(
    cells: &[TerminalCell],
    row: usize,
    selection: Option<SelectionRange>,
) -> Vec<RenderCell> {
    cells[..significant_len(cells)]
        .iter()
        .enumerate()
        .filter(|(_, cell)| !is_wide_spacer(cell))
        .map(|(column, cell)| RenderCell {
            column,
            columns: if cell.wide { 2 } else { 1 },
            text: cell.text.to_string(),
            style: RenderStyle::from_cell(cell, is_selected(selection, row, column)),
        })
        .collect()
}

fn is_selected(selection: Option<SelectionRange>, row: usize, column: usize) -> bool {
    selection
        .map(|range| range.contains(GridPoint { row, column }))
        .unwrap_or(false)
}

fn cells_to_text(cells: &[TerminalCell]) -> String {
    let mut out = String::new();
    for cell in &cells[..significant_len(cells)] {
        push_cell_text(&mut out, cell);
    }
    out
}

fn significant_len(cells: &[TerminalCell]) -> usize {
    cells
        .iter()
        .rposition(|cell| !cell.is_blank())
        .map(|idx| idx + 1)
        .unwrap_or(0)
}

fn push_escaped_cell(out: &mut String, cell: &TerminalCell) {
    if is_wide_spacer(cell) {
        return;
    }
    for ch in cell.text.chars() {
        push_escaped_char(out, ch);
    }
}

fn push_escaped_char(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        _ => out.push(ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{MouseMode, RenderableContentOwned};
    use crate::terminal_grid::{
        TerminalCell, TerminalColors, TerminalLineMetadata, TerminalSemanticPrompt,
    };

    fn cell(text: &str) -> TerminalCell {
        TerminalCell {
            text: text.to_string().into(),
            ..TerminalCell::blank()
        }
    }

    #[test]
    fn markup_escapes_text_cells() {
        let cells = [cell("<"), cell("&"), cell(">")];
        let markup = cells_to_markup(&cells, 0, None);
        assert!(markup.contains("&lt;&amp;&gt;"));
    }

    #[test]
    fn markup_trims_plain_blank_tail() {
        let cells = [
            cell("o"),
            cell("k"),
            TerminalCell::blank(),
            TerminalCell::blank(),
        ];
        let markup = cells_to_markup(&cells, 0, None);
        assert!(markup.contains(">ok</span>"));
        assert!(!markup.contains("ok  "));
    }

    #[test]
    fn markup_preserves_styled_blank_tail() {
        let mut styled_blank = TerminalCell::blank();
        styled_blank.bg = Some(TerminalRgb::from_hex("#ff0000"));
        let cells = [cell("x"), styled_blank];
        let markup = cells_to_markup(&cells, 0, None);
        assert!(markup.contains(">x</span>"));
        assert!(markup.contains("> </span>"));
    }

    #[test]
    fn markup_marks_selected_cells_without_changing_text() {
        let cells = [cell("a"), cell("b"), cell("c"), cell("d")];
        let selection = SelectionRange::new(
            GridPoint { row: 0, column: 1 },
            GridPoint { row: 0, column: 3 },
        );
        let markup = cells_to_markup(&cells, 0, Some(selection));
        assert!(markup.contains(">a</span>"));
        assert!(markup.contains("background=\"#264f78\">bc</span>"));
        assert!(markup.contains(">d</span>"));
    }

    #[test]
    fn runs_group_adjacent_cells_by_style_and_selection() {
        let cells = [cell("a"), cell("b"), cell("c"), cell("d")];
        let selection = SelectionRange::new(
            GridPoint { row: 0, column: 1 },
            GridPoint { row: 0, column: 3 },
        );
        let runs = cells_to_runs(&cells, 0, Some(selection));
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].start_column, 0);
        assert_eq!(runs[0].columns, 1);
        assert_eq!(runs[0].text, "a");
        assert!(!runs[0].style.selected);
        assert_eq!(runs[1].start_column, 1);
        assert_eq!(runs[1].columns, 2);
        assert_eq!(runs[1].text, "bc");
        assert!(runs[1].style.selected);
        assert_eq!(runs[2].start_column, 3);
        assert_eq!(runs[2].columns, 1);
        assert_eq!(runs[2].text, "d");
        assert!(!runs[2].style.selected);
    }

    #[test]
    fn render_cells_keep_exact_columns_across_styled_spaces() {
        let mut suggestion_space = cell(" ");
        suggestion_space.fg = Some(TerminalRgb::from_hex("#737373"));
        let mut suggestion = cell("s");
        suggestion.fg = Some(TerminalRgb::from_hex("#737373"));
        let cells = [cell("a"), suggestion_space, suggestion, cell("b")];
        assert_eq!(LinePaint::new(&cells, 0, None).text, "a sb");
        assert_eq!(
            render_cells(&cells, 0, None)
                .iter()
                .map(|cell| (
                    cell.column,
                    cell.columns,
                    cell.text.as_ref(),
                    cell.style.fg.map(|color| color.to_string())
                ))
                .collect::<Vec<_>>(),
            vec![
                (0, 1, "a", None),
                (1, 1, " ", Some("#737373".to_string())),
                (2, 1, "s", Some("#737373".to_string())),
                (3, 1, "b", None),
            ]
        );
    }

    #[test]
    fn text_and_markup_preserve_zerowidth_combining_marks() {
        let composed = cell("e\u{0301}");
        let cells = [cell("x"), composed, cell("y")];
        assert_eq!(cells_to_text(&cells), "xe\u{0301}y");
        let markup = cells_to_markup(&cells, 0, None);
        assert!(markup.contains("xe\u{0301}y"));
    }

    #[test]
    fn text_and_runs_skip_wide_char_spacer_cells() {
        let mut wide = cell("中");
        wide.wide = true;
        let mut spacer = TerminalCell::blank();
        spacer.wide_spacer = true;
        let cells = [cell("a"), wide, spacer, cell("b")];
        assert_eq!(cells_to_text(&cells), "a中b");
        let runs = cells_to_runs(&cells, 0, None);
        let placed = runs
            .iter()
            .map(|run| (run.start_column, run.columns, run.text.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(placed, [(0, 1, "a"), (1, 2, "中"), (3, 1, "b")]);
    }

    #[test]
    fn renderer_exports_structured_history_and_input_lines() {
        let content = RenderableContentOwned {
            lines: vec![
                vec![cell("o"), cell("l"), cell("d")].into(),
                vec![cell("n"), cell("e"), cell("w")].into(),
            ],
            line_metadata: vec![TerminalLineMetadata::default(); 2],
            cursor_line: 1,
            cursor_col: 3,
            cursor_visible: true,
            display_offset: 0,
            viewport_top: 0,
            colors: TerminalColors::default(),
            mouse: MouseMode::default(),
        };
        let frame = Renderer::render_frame_with_selection(&content, None);
        assert_eq!(frame.lines.len(), 2);
        assert_eq!(frame.lines[0].region, RenderRegion::History);
        assert_eq!(frame.lines[0].text, "old");
        assert_eq!(frame.lines[0].runs[0].text, "old");
        assert_eq!(frame.lines[1].region, RenderRegion::Input);
        assert_eq!(frame.lines[1].text, "new");
        assert_eq!(frame.lines[1].runs[0].start_column, 0);
        assert_eq!(frame.input_text, "new");
    }

    #[test]
    fn unchanged_lines_share_their_rendering_between_frames() {
        let line =
            |text: &str| -> TerminalLine { text.chars().map(|ch| cell(&ch.to_string())).collect() };
        let mut content = RenderableContentOwned {
            lines: vec![line("first"), line("second"), line("third")],
            line_metadata: vec![TerminalLineMetadata::default(); 3],
            cursor_line: 2,
            cursor_col: 0,
            cursor_visible: true,
            display_offset: 0,
            viewport_top: 0,
            colors: TerminalColors::default(),
            mouse: MouseMode::default(),
        };
        let before = Renderer::render_frame_for_paint(&content, None);
        content.lines[1] = line("changed");
        let after = Renderer::render_frame_for_paint(&content, None);
        let shared = before
            .lines
            .iter()
            .zip(&after.lines)
            .map(|(before, after)| Arc::ptr_eq(&before.paint, &after.paint))
            .collect::<Vec<_>>();
        assert_eq!(shared, [true, false, true]);

        let selection = SelectionRange::new(
            GridPoint { row: 0, column: 1 },
            GridPoint { row: 0, column: 3 },
        );
        let selected = Renderer::render_frame_for_paint(&content, Some(selection));
        assert!(selected.lines[0].runs[1].style.selected);
        assert!(Arc::ptr_eq(&selected.lines[2].paint, &after.lines[2].paint));
        assert!(!after.lines[0].runs[0].style.selected);
    }

    #[test]
    fn paint_frame_skips_snapshot_only_markup_cells_and_command_blocks() {
        let content = RenderableContentOwned {
            lines: vec![
                vec![cell("$"), cell(" "), cell("c")].into(),
                vec![cell("o"), cell("k")].into(),
            ],
            line_metadata: vec![
                TerminalLineMetadata {
                    semantic_prompt: TerminalSemanticPrompt::Prompt,
                    ..TerminalLineMetadata::default()
                },
                TerminalLineMetadata::default(),
            ],
            cursor_line: 0,
            cursor_col: 3,
            cursor_visible: true,
            display_offset: 0,
            viewport_top: 0,
            colors: TerminalColors::default(),
            mouse: MouseMode::default(),
        };

        let frame = Renderer::render_frame_for_paint(&content, None);

        assert!(frame.history_markup.is_empty());
        assert!(frame.input_markup.is_empty());
        assert!(frame.command_blocks.is_empty());
        assert!(frame.lines.iter().all(|line| line.markup.is_empty()));
        assert!(frame.lines.iter().all(|line| line.cells.is_empty()));
        assert_eq!(frame.lines[0].text, "$ c");
        assert_eq!(frame.lines[0].runs[0].text, "$ c");
        assert_eq!(frame.input_text, "$ c");
    }

    #[test]
    fn renderer_marks_soft_wrapped_cursor_line_as_single_input_region() {
        let content = RenderableContentOwned {
            lines: vec![
                vec![cell("o"), cell("l"), cell("d")].into(),
                vec![cell("l"), cell("o"), cell("n"), cell("g")].into(),
                vec![cell("c"), cell("m"), cell("d")].into(),
            ],
            line_metadata: vec![
                TerminalLineMetadata::default(),
                TerminalLineMetadata {
                    wrapped: true,
                    ..TerminalLineMetadata::default()
                },
                TerminalLineMetadata {
                    wrap_continuation: true,
                    ..TerminalLineMetadata::default()
                },
            ],
            cursor_line: 2,
            cursor_col: 3,
            cursor_visible: true,
            display_offset: 0,
            viewport_top: 0,
            colors: TerminalColors::default(),
            mouse: MouseMode::default(),
        };
        let frame = Renderer::render_frame_with_selection(&content, None);
        assert_eq!(frame.lines[0].region, RenderRegion::History);
        assert_eq!(frame.lines[1].region, RenderRegion::Input);
        assert_eq!(frame.lines[2].region, RenderRegion::Input);
        assert_eq!(frame.input_text, "cmd");
        assert!(frame.input_markup.contains('\n'));
    }

    #[test]
    fn renderer_marks_semantic_prompt_continuations_as_input_region() {
        let content = RenderableContentOwned {
            lines: vec![
                vec![cell("o"), cell("l"), cell("d")].into(),
                vec![cell(">"), cell(" "), cell("a")].into(),
                vec![cell("b"), cell("c")].into(),
            ],
            line_metadata: vec![
                TerminalLineMetadata::default(),
                TerminalLineMetadata {
                    semantic_prompt: TerminalSemanticPrompt::Prompt,
                    ..TerminalLineMetadata::default()
                },
                TerminalLineMetadata {
                    semantic_prompt: TerminalSemanticPrompt::Continuation,
                    ..TerminalLineMetadata::default()
                },
            ],
            cursor_line: 2,
            cursor_col: 2,
            cursor_visible: true,
            display_offset: 0,
            viewport_top: 0,
            colors: TerminalColors::default(),
            mouse: MouseMode::default(),
        };
        let frame = Renderer::render_frame_with_selection(&content, None);
        assert_eq!(frame.lines[0].region, RenderRegion::History);
        assert_eq!(frame.lines[1].region, RenderRegion::Input);
        assert_eq!(frame.lines[2].region, RenderRegion::Input);
        assert_eq!(frame.input_text, "bc");
    }

    #[test]
    fn renderer_exports_prompt_delimited_command_blocks() {
        let content = RenderableContentOwned {
            lines: vec![
                vec![cell("p")].into(),
                vec![cell(">")].into(),
                vec![cell("o")].into(),
                vec![cell("p")].into(),
            ],
            line_metadata: vec![
                TerminalLineMetadata {
                    semantic_prompt: TerminalSemanticPrompt::Prompt,
                    ..TerminalLineMetadata::default()
                },
                TerminalLineMetadata {
                    semantic_prompt: TerminalSemanticPrompt::Continuation,
                    ..TerminalLineMetadata::default()
                },
                TerminalLineMetadata::default(),
                TerminalLineMetadata {
                    semantic_prompt: TerminalSemanticPrompt::Prompt,
                    ..TerminalLineMetadata::default()
                },
            ],
            cursor_line: 3,
            cursor_col: 1,
            cursor_visible: true,
            display_offset: 0,
            viewport_top: 0,
            colors: TerminalColors::default(),
            mouse: MouseMode::default(),
        };
        let frame = Renderer::render_frame_with_selection(&content, None);
        assert_eq!(frame.command_blocks.len(), 2);
        assert_eq!(frame.command_blocks[0].prompt_start_row, 0);
        assert_eq!(frame.command_blocks[0].prompt_end_row, 1);
        assert_eq!(frame.command_blocks[0].output_start_row(), Some(2));
        assert_eq!(frame.command_blocks[0].output_end_row(), Some(2));
        assert_eq!(frame.command_blocks[1].prompt_start_row, 3);
        assert_eq!(frame.command_blocks[1].output_start_row(), None);
    }
}
