use crate::mouse::MouseGridPosition;
use crate::terminal_grid::{
    MouseMode, TerminalCell, TerminalColors, TerminalContent, TerminalLine, TerminalLineMetadata,
    TerminalSemanticContent, TerminalSemanticPrompt, UnderlineStyle,
};
use crate::terminal_palette::{TerminalPalette, TerminalRgb, default_terminal_palette};
use libghostty_vt::render::{CellIteration, Colors};
use libghostty_vt::render::{CellIterator, Dirty, RowIterator};
use libghostty_vt::screen::{
    Cell, CellContentTag, CellSemanticContent, CellWide, RowSemanticPrompt,
};
use libghostty_vt::style::{Id as StyleId, RgbColor, StyleColor, Underline};
use libghostty_vt::terminal::{Mode, Point, PointCoordinate};
use libghostty_vt::{Error, RenderState, Terminal};
use std::borrow::Cow;

pub struct GhosttySnapshotter {
    render_state: RenderState<'static>,
    row_iter: RowIterator<'static>,
    cell_iter: CellIterator<'static>,
    lines: Vec<TerminalLine>,
    line_metadata: Vec<TerminalLineMetadata>,
    converted_rows: usize,
    palette_id: Option<&'static str>,
}

impl GhosttySnapshotter {
    pub fn new() -> libghostty_vt::error::Result<Self> {
        Ok(Self {
            render_state: RenderState::new()?,
            row_iter: RowIterator::new()?,
            cell_iter: CellIterator::new()?,
            lines: Vec::new(),
            line_metadata: Vec::new(),
            converted_rows: 0,
            palette_id: None,
        })
    }

    pub fn invalidate(&mut self) {
        self.lines.clear();
        self.line_metadata.clear();
    }

    pub fn snapshot(
        &mut self,
        terminal: &Terminal<'static, 'static>,
    ) -> libghostty_vt::error::Result<TerminalContent> {
        let scrollbar = terminal.scrollbar()?;
        let snapshot = self.render_state.update(terminal)?;
        let colors = snapshot.colors()?;
        let cursor = snapshot.cursor_viewport()?;
        let cursor_visible = snapshot.cursor_visible()? && cursor.is_some();
        let cursor_line = cursor.map(|cursor| i32::from(cursor.y)).unwrap_or(-1);
        let cursor_col = cursor.map(|cursor| i32::from(cursor.x)).unwrap_or(-1);
        let rows = usize::from(snapshot.rows()?);
        let cols = usize::from(snapshot.cols()?);
        let dirty = snapshot.dirty()?;
        let palette = default_terminal_palette();
        let rebuild_all = dirty == Dirty::Full
            || self.lines.len() != rows
            || self.lines.iter().any(|line| line.len() != cols)
            || self.palette_id != Some(palette.id);
        self.converted_rows = 0;
        if dirty != Dirty::Clean || rebuild_all {
            if rebuild_all {
                self.lines.clear();
                self.line_metadata.clear();
                self.lines.reserve(rows);
                self.line_metadata.reserve(rows);
            }
            let mut row_iter = self.row_iter.update(&snapshot)?;
            let mut row_index = 0;
            while let Some(row) = row_iter.next() {
                if rebuild_all || row.dirty()? {
                    let metadata = line_metadata_from_ghostty(row.raw_row()?)?;
                    let mut line = Vec::with_capacity(cols);
                    let mut semantic_contents = Vec::with_capacity(cols);
                    let mut cell_iter = self.cell_iter.update(row)?;
                    let mut style = None;
                    while let Some(cell) = cell_iter.next() {
                        let raw = cell.raw_cell()?;
                        line.push(terminal_cell_from_ghostty(cell, raw, &colors, &mut style)?);
                        semantic_contents.push(semantic_content(raw)?);
                    }
                    let line = TerminalLine::from_cells_with_semantics(line, semantic_contents);
                    if rebuild_all {
                        self.lines.push(line);
                        self.line_metadata.push(metadata);
                    } else {
                        self.lines[row_index] = line;
                        self.line_metadata[row_index] = metadata;
                    }
                    self.converted_rows += 1;
                }
                row.set_dirty(false)?;
                row_index += 1;
            }
            snapshot.set_dirty(Dirty::Clean)?;
        }
        self.palette_id = Some(palette.id);

        Ok(TerminalContent {
            lines: self.lines.clone(),
            line_metadata: self.line_metadata.clone(),
            cursor_line,
            cursor_col,
            cursor_visible,
            viewport_top: scrollbar.offset as usize,
            display_offset: scrollbar
                .total
                .saturating_sub(scrollbar.len)
                .saturating_sub(scrollbar.offset) as usize,
            colors: TerminalColors {
                foreground: rgb_to_hex(colors.foreground),
                background: rgb_to_hex(colors.background),
                cursor: Some(
                    colors
                        .cursor
                        .map(rgb_to_hex)
                        .unwrap_or_else(|| palette.cursor.to_string()),
                ),
            },
            mouse: mouse_mode(terminal),
        })
    }

    pub fn last_converted_rows(&self) -> usize {
        self.converted_rows
    }
}

pub fn hyperlink_at(
    terminal: &Terminal<'static, 'static>,
    position: MouseGridPosition,
) -> Option<String> {
    let point = Point::Viewport(PointCoordinate {
        x: position.column,
        y: u32::from(position.row),
    });
    let cell = terminal.grid_ref(point).ok()?;
    let mut uri = Vec::new();
    if let Err(Error::OutOfSpace { required }) = cell.hyperlink_uri(&mut uri) {
        uri.resize(required, 0);
        cell.hyperlink_uri(&mut uri).ok()?;
    }
    String::from_utf8(uri).ok().filter(|uri| !uri.is_empty())
}

pub fn mouse_mode(terminal: &Terminal<'static, 'static>) -> MouseMode {
    MouseMode {
        click: terminal.mode(Mode::NORMAL_MOUSE).unwrap_or(false)
            || terminal.mode(Mode::X10_MOUSE).unwrap_or(false),
        drag: terminal.mode(Mode::BUTTON_MOUSE).unwrap_or(false),
        motion: terminal.mode(Mode::ANY_MOUSE).unwrap_or(false),
        sgr: terminal.mode(Mode::SGR_MOUSE).unwrap_or(false),
        utf8: terminal.mode(Mode::UTF8_MOUSE).unwrap_or(false),
    }
}

fn line_metadata_from_ghostty(
    row: libghostty_vt::screen::Row,
) -> libghostty_vt::error::Result<TerminalLineMetadata> {
    Ok(TerminalLineMetadata {
        wrapped: row.is_wrapped()?,
        wrap_continuation: row.is_wrap_continuation()?,
        semantic_prompt: match row.semantic_prompt()? {
            RowSemanticPrompt::None => TerminalSemanticPrompt::None,
            RowSemanticPrompt::Prompt => TerminalSemanticPrompt::Prompt,
            RowSemanticPrompt::Continuation => TerminalSemanticPrompt::Continuation,
        },
    })
}

fn semantic_content(cell: Cell) -> libghostty_vt::error::Result<TerminalSemanticContent> {
    Ok(match cell.semantic_content()? {
        CellSemanticContent::Output => TerminalSemanticContent::Output,
        CellSemanticContent::Input => TerminalSemanticContent::Input,
        CellSemanticContent::Prompt => TerminalSemanticContent::Prompt,
    })
}

fn terminal_cell_from_ghostty(
    cell: &CellIteration<'_, '_>,
    raw: Cell,
    colors: &Colors,
    previous_style: &mut Option<(StyleId, TerminalCell)>,
) -> libghostty_vt::error::Result<TerminalCell> {
    let wide = raw.wide()?;
    let styled = if raw.has_styling()? {
        let id = raw.style_id()?;
        match previous_style {
            Some((previous_id, styled)) if *previous_id == id => styled.clone(),
            _ => {
                let styled = styled_blank(cell, colors)?;
                *previous_style = Some((id, styled.clone()));
                styled
            }
        }
    } else {
        TerminalCell {
            bg: match raw.content_tag()? {
                CellContentTag::BgColorPalette => {
                    style_color(StyleColor::Palette(raw.bg_color_palette()?), colors)
                }
                CellContentTag::BgColorRgb => Some(terminal_color(raw.bg_color_rgb()?)),
                CellContentTag::Codepoint | CellContentTag::CodepointGrapheme => None,
            },
            ..TerminalCell::blank()
        }
    };
    Ok(TerminalCell {
        text: cell_text(cell, raw)?,
        wide: wide == CellWide::Wide,
        wide_spacer: matches!(wide, CellWide::SpacerTail | CellWide::SpacerHead),
        ..styled
    })
}

fn cell_text(
    cell: &CellIteration<'_, '_>,
    raw: Cell,
) -> libghostty_vt::error::Result<Cow<'static, str>> {
    if !raw.has_text()? {
        return Ok(Cow::Borrowed(" "));
    }
    if raw.content_tag()? == CellContentTag::Codepoint {
        let character = char::from_u32(raw.codepoint()?).unwrap_or(char::REPLACEMENT_CHARACTER);
        return Ok(match u8::try_from(character) {
            Ok(byte) if byte.is_ascii() => Cow::Borrowed(ascii_text(byte)),
            _ => Cow::Owned(character.to_string()),
        });
    }
    Ok(Cow::Owned(cell.graphemes()?.into_iter().collect()))
}

fn ascii_text(byte: u8) -> &'static str {
    static ASCII: [u8; 128] = {
        let mut table = [0; 128];
        let mut index = 0;
        while index < table.len() {
            table[index] = index as u8;
            index += 1;
        }
        table
    };
    let index = usize::from(byte);
    std::str::from_utf8(&ASCII[index..=index]).expect("ASCII byte")
}

fn styled_blank(
    cell: &CellIteration<'_, '_>,
    colors: &Colors,
) -> libghostty_vt::error::Result<TerminalCell> {
    let style = cell.style()?;
    let mut fg = style_color(style.fg_color, colors);
    let mut bg = style_color(style.bg_color, colors);
    let visible_fg = |fg: Option<TerminalRgb>| fg.unwrap_or(terminal_color(colors.foreground));
    let visible_bg = |bg: Option<TerminalRgb>| bg.unwrap_or(terminal_color(colors.background));
    if style.inverse {
        (fg, bg) = (Some(visible_bg(bg)), Some(visible_fg(fg)));
    }
    if style.faint {
        fg = Some(visible_fg(fg).mixed_with(visible_bg(bg)));
    }
    if style.invisible {
        fg = Some(visible_bg(bg));
    }
    Ok(TerminalCell {
        fg,
        bg,
        bold: style.bold,
        italic: style.italic,
        underline: match style.underline {
            Underline::None => None,
            Underline::Single => Some(UnderlineStyle::Single),
            Underline::Double => Some(UnderlineStyle::Double),
            Underline::Curly => Some(UnderlineStyle::Curly),
            Underline::Dotted => Some(UnderlineStyle::Dotted),
            Underline::Dashed => Some(UnderlineStyle::Dashed),
            _ => Some(UnderlineStyle::Single),
        },
        underline_color: style_color(style.underline_color, colors),
        inverse: style.inverse,
        strikeout: style.strikethrough,
        overline: style.overline,
        ..TerminalCell::blank()
    })
}

fn style_color(color: StyleColor, colors: &Colors) -> Option<TerminalRgb> {
    match color {
        StyleColor::None => None,
        StyleColor::Palette(index) => Some(terminal_color(colors.palette[usize::from(index.0)])),
        StyleColor::Rgb(color) => Some(terminal_color(color)),
    }
}

fn terminal_color(color: RgbColor) -> TerminalRgb {
    TerminalRgb::new(color.r, color.g, color.b)
}

fn rgb_to_hex(color: RgbColor) -> String {
    terminal_color(color).to_string()
}

pub fn apply_terminal_palette(
    terminal: &mut Terminal<'static, 'static>,
    palette: &TerminalPalette,
) -> libghostty_vt::error::Result<()> {
    let mut indexed = terminal.default_color_palette()?;
    for (target, color) in indexed.0.iter_mut().zip(palette.indexed) {
        *target = terminal_rgb(color);
    }
    terminal
        .set_default_fg_color(Some(terminal_rgb(palette.foreground)))?
        .set_default_bg_color(Some(terminal_rgb(palette.background)))?
        .set_default_cursor_color(Some(terminal_rgb(palette.cursor)))?
        .set_default_color_palette(Some(indexed))?;
    Ok(())
}

fn terminal_rgb(color: &str) -> RgbColor {
    let color = TerminalRgb::from_hex(color);
    RgbColor {
        r: color.red,
        g: color.green,
        b: color.blue,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libghostty_vt::TerminalOptions;

    #[test]
    fn snapshot_exports_soft_wrap_metadata() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 4,
            rows: 3,
            max_scrollback: 100,
        })
        .expect("terminal");
        terminal.vt_write(b"abcde");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");
        let snapshot = snapshotter.snapshot(&terminal).expect("snapshot");
        assert!(snapshot.line_metadata[0].wrapped);
        assert!(snapshot.line_metadata[1].wrap_continuation);
    }

    #[test]
    fn snapshot_uses_app_palette_for_raw_vt_default_colors() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 4,
            rows: 3,
            max_scrollback: 100,
        })
        .expect("terminal");
        apply_terminal_palette(&mut terminal, default_terminal_palette()).expect("palette");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");
        let snapshot = snapshotter.snapshot(&terminal).expect("snapshot");
        assert_eq!(
            snapshot.colors.background,
            default_terminal_palette().background
        );
        assert_eq!(
            snapshot.colors.cursor.as_deref(),
            Some(default_terminal_palette().cursor)
        );
    }

    #[test]
    fn snapshot_preserves_osc_palette_overrides() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 4,
            rows: 3,
            max_scrollback: 100,
        })
        .expect("terminal");
        apply_terminal_palette(&mut terminal, default_terminal_palette()).expect("palette");
        terminal.vt_write(b"\x1b]4;1;rgb:12/34/56\x07\x1b[31mR");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");
        let snapshot = snapshotter.snapshot(&terminal).expect("snapshot");

        assert_eq!(
            snapshot.lines[0][0].fg,
            Some(TerminalRgb::from_hex("#123456"))
        );
    }

    #[test]
    fn snapshot_preserves_osc133_cell_semantics() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 24,
            rows: 3,
            max_scrollback: 100,
        })
        .expect("terminal");
        terminal.vt_write(b"\x1b]133;A\x07header on main \xe2\x9d\xaf \x1b]133;B\x07echo > file");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");
        let snapshot = snapshotter.snapshot(&terminal).expect("snapshot");
        let line = &snapshot.lines[0];
        let input_start = line
            .iter()
            .enumerate()
            .position(|(column, _)| line.semantic_content(column) == TerminalSemanticContent::Input)
            .expect("input semantic cell");
        assert_eq!(line[input_start].text, "e");
        assert!(
            (0..input_start)
                .all(|column| { line.semantic_content(column) == TerminalSemanticContent::Prompt })
        );
    }

    #[test]
    fn snapshot_marks_empty_osc133_input_cells() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 24,
            rows: 3,
            max_scrollback: 100,
        })
        .expect("terminal");
        terminal.vt_write(b"\x1b]133;A\x07spaced prompt \x1b]133;B\x07");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");
        let snapshot = snapshotter.snapshot(&terminal).expect("snapshot");
        let line = &snapshot.lines[0];
        assert_eq!(line.semantic_content(13), TerminalSemanticContent::Prompt);
        assert_eq!(line.semantic_content(14), TerminalSemanticContent::Output);
    }

    #[test]
    fn snapshot_resolves_ansi_colors_from_the_selected_palette() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 4,
            rows: 3,
            max_scrollback: 100,
        })
        .expect("terminal");
        apply_terminal_palette(&mut terminal, default_terminal_palette()).expect("palette");
        terminal.vt_write(b"\x1b[31mR");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");
        let snapshot = snapshotter.snapshot(&terminal).expect("snapshot");

        assert_eq!(
            snapshot.lines[0][0].fg,
            Some(TerminalRgb::from_hex(default_terminal_palette().indexed[1]))
        );
    }

    fn first_cells(output: &[u8]) -> Vec<TerminalCell> {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 6,
            rows: 1,
            max_scrollback: 0,
        })
        .expect("terminal");
        apply_terminal_palette(&mut terminal, default_terminal_palette()).expect("palette");
        terminal.vt_write(output);
        let snapshot = GhosttySnapshotter::new()
            .expect("snapshotter")
            .snapshot(&terminal)
            .expect("snapshot");
        snapshot.lines[0].to_vec()
    }

    #[test]
    fn snapshot_swaps_colors_of_inverse_text() {
        let palette = default_terminal_palette();
        let red = TerminalRgb::from_hex(palette.indexed[1]);
        let cells = first_cells(b"\x1b[7mA\x1b[31mB");
        assert_eq!(cells[0].fg, Some(palette.background_rgb()));
        assert_eq!(cells[0].bg, Some(palette.foreground_rgb()));
        assert_eq!(cells[1].fg, Some(palette.background_rgb()));
        assert_eq!(cells[1].bg, Some(red));
    }

    #[test]
    fn snapshot_dims_faint_text_and_hides_invisible_text() {
        let palette = default_terminal_palette();
        let cells = first_cells(b"\x1b[2mA\x1b[0;8mB");
        assert_eq!(
            cells[0].fg,
            Some(
                palette
                    .foreground_rgb()
                    .mixed_with(palette.background_rgb())
            )
        );
        assert_eq!(cells[1].text, "B");
        assert_eq!(cells[1].fg, Some(palette.background_rgb()));
    }

    #[test]
    fn snapshot_keeps_the_background_of_erased_cells() {
        let palette = default_terminal_palette();
        let cells = first_cells(b"\x1b[44m\x1b[K");
        let blue = Some(TerminalRgb::from_hex(palette.indexed[4]));
        assert!(cells.iter().all(|cell| cell.bg == blue && cell.text == " "));
        let cells = first_cells(b"\x1b[48;2;1;2;3m\x1b[K");
        assert_eq!(cells[5].bg, Some(TerminalRgb::new(1, 2, 3)));
    }

    #[test]
    fn snapshot_distinguishes_underline_styles_and_colors() {
        let cells = first_cells(b"\x1b[4:3m\x1b[58:2::255:0:0mA\x1b[0;4:4mB\x1b[0;53mC");
        assert_eq!(cells[0].underline, Some(UnderlineStyle::Curly));
        assert_eq!(cells[0].underline_color, Some(TerminalRgb::new(255, 0, 0)));
        assert_eq!(cells[1].underline, Some(UnderlineStyle::Dotted));
        assert_eq!(cells[1].underline_color, None);
        assert!(cells[2].overline);
    }

    #[test]
    fn snapshot_rebuilds_only_dirty_rows() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 80,
            rows: 55,
            max_scrollback: 100,
        })
        .expect("terminal");
        let mut snapshotter = GhosttySnapshotter::new().expect("snapshotter");

        snapshotter.snapshot(&terminal).expect("initial snapshot");
        assert_eq!(snapshotter.last_converted_rows(), 55);
        snapshotter.snapshot(&terminal).expect("clean snapshot");
        assert_eq!(snapshotter.last_converted_rows(), 0);

        terminal.vt_write(b"x");
        let snapshot = snapshotter.snapshot(&terminal).expect("partial snapshot");
        assert_eq!(snapshotter.last_converted_rows(), 1);
        assert_eq!(snapshot.lines[0][0].text, "x");

        snapshotter.palette_id = Some("different-palette");
        snapshotter.snapshot(&terminal).expect("palette snapshot");
        assert_eq!(snapshotter.last_converted_rows(), 55);
    }
}
