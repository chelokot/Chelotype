use crate::selection::{GridPoint, SelectionRange};
use crate::text_width::display_columns;
use libghostty_vt::Terminal;
use libghostty_vt::error::Result;
use libghostty_vt::fmt::{Format, Formatter, FormatterOptions};
use libghostty_vt::screen::CellWide;
use libghostty_vt::terminal::{Point, PointCoordinate};

pub struct HistoryText {
    folded: String,
    row_starts: Vec<usize>,
}

impl HistoryText {
    pub fn read(terminal: &Terminal<'static, 'static>) -> Result<Self> {
        let columns = usize::from(terminal.cols()?);
        let options = FormatterOptions::new()
            .with_format(Format::Plain)
            .with_unwrap(false)
            .with_trim(true);
        let mut formatter = Formatter::new(terminal, options)?;
        let mut bytes = vec![0; formatter.format_len()?];
        let length = formatter.format_buf(&mut bytes)?;
        let text = String::from_utf8_lossy(&bytes[..length]);

        let mut folded = String::with_capacity(text.len());
        let mut row_starts = Vec::new();
        for (row, line) in text.split('\n').enumerate() {
            row_starts.push(folded.len());
            folded.extend(line.chars().map(fold_case));
            let first_cell = Point::Screen(PointCoordinate {
                x: 0,
                y: row as u32,
            });
            if terminal.grid_ref(first_cell)?.row()?.is_wrapped()? {
                let trimmed = columns.saturating_sub(display_columns(line));
                let last_cell = Point::Screen(PointCoordinate {
                    x: columns.saturating_sub(1) as u16,
                    y: row as u32,
                });
                let last_cell = terminal.grid_ref(last_cell)?.cell()?;
                let pushed_wide = usize::from(last_cell.wide()? == CellWide::SpacerHead);
                folded.extend(std::iter::repeat_n(
                    ' ',
                    trimmed.saturating_sub(pushed_wide),
                ));
            } else {
                folded.push('\n');
            }
        }
        Ok(Self { folded, row_starts })
    }

    pub fn find(&self, query: &str) -> Vec<SelectionRange> {
        let query = query.chars().map(fold_case).collect::<String>();
        if query.is_empty() {
            return Vec::new();
        }
        self.folded
            .match_indices(&query)
            .map(|(start, found)| {
                let last = found.chars().next_back().map_or(0, char::len_utf8);
                let end = start + found.len();
                SelectionRange {
                    start: self.point(start, start),
                    end: self.point(end - last, end),
                }
            })
            .collect()
    }

    fn point(&self, inside: usize, offset: usize) -> GridPoint {
        let row = self.row_starts.partition_point(|start| *start <= inside) - 1;
        GridPoint {
            row,
            column: display_columns(&self.folded[self.row_starts[row]..offset]),
        }
    }
}

fn fold_case(character: char) -> char {
    if character.is_ascii() {
        return character.to_ascii_lowercase();
    }
    let mut lowercase = character.to_lowercase();
    match (lowercase.next(), lowercase.next()) {
        (Some(single), None) => single,
        _ => character,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libghostty_vt::TerminalOptions;

    fn find(output: &str, query: &str) -> Vec<[(usize, usize); 2]> {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 10,
            rows: 2,
            max_scrollback: 1_000_000,
        })
        .expect("terminal");
        terminal.vt_write(output.as_bytes());
        HistoryText::read(&terminal)
            .expect("history text")
            .find(query)
            .into_iter()
            .map(|range| [range.start, range.end].map(|point| (point.row, point.column)))
            .collect()
    }

    #[test]
    fn finds_every_match_from_the_oldest_row_ignoring_case() {
        let output = "Error 1\r\n\r\nok\r\nno error\r\nERROR";
        assert_eq!(
            find(output, "error"),
            [[(0, 0), (0, 5)], [(3, 3), (3, 8)], [(4, 0), (4, 5)]]
        );
        assert_eq!(find(output, "warning"), [[(0, 0); 2]; 0]);
        assert_eq!(find(output, ""), [[(0, 0); 2]; 0]);
    }

    #[test]
    fn measures_wide_and_non_latin_text_in_columns() {
        assert_eq!(find("漢字 Привет", "привет"), [[(0, 5), (1, 1)]]);
        assert_eq!(find("漢字 x", "字"), [[(0, 2), (0, 4)]]);
    }

    #[test]
    fn matches_across_soft_wraps_but_not_across_lines() {
        assert_eq!(find("12345 789 abc", "789 abc"), [[(0, 6), (1, 3)]]);
        assert_eq!(find("1234567890", "90"), [[(0, 8), (0, 10)]]);
        assert_eq!(find("12345678 漢", "8 漢"), [[(0, 7), (1, 2)]]);
        assert_eq!(find("123456789漢", "9漢"), [[(0, 8), (1, 2)]]);
        assert_eq!(find("one\r\ntwo", "onetwo"), [[(0, 0); 2]; 0]);
    }
}
