use crate::mouse::MouseGridPosition;
use crate::terminal_grid::TerminalContent;
use serde::Serialize;
use std::ops::Range;

const URL_PREFIXES: [&str; 4] = ["https://", "http://", "file://", "mailto:"];

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Link {
    pub uri: String,
    pub spans: Vec<LinkSpan>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct LinkSpan {
    pub row: usize,
    pub column: usize,
    pub columns: usize,
}

struct LinkCell<'a> {
    row: usize,
    column: usize,
    columns: usize,
    text: &'a str,
}

impl LinkCell<'_> {
    fn position(&self) -> MouseGridPosition {
        MouseGridPosition {
            row: self.row as u16,
            column: self.column as u16,
        }
    }

    fn contains(&self, position: MouseGridPosition) -> bool {
        self.row == usize::from(position.row)
            && (self.column..self.column + self.columns).contains(&usize::from(position.column))
    }

    fn delimits_url(&self) -> bool {
        self.text
            .chars()
            .all(|character| character.is_whitespace() || "<>\"`|│".contains(character))
    }
}

pub fn link_at(
    content: &TerminalContent,
    position: MouseGridPosition,
    hyperlink_at: impl Fn(MouseGridPosition) -> Option<String>,
) -> Option<Link> {
    let cells = soft_wrapped_line(content, usize::from(position.row));
    let pointed = cells.iter().position(|cell| cell.contains(position))?;
    if let Some(uri) = hyperlink_at(position) {
        let range = surrounding(&cells, pointed, |cell| {
            hyperlink_at(cell.position()).as_ref() == Some(&uri)
        });
        return Some(Link {
            uri,
            spans: spans(&cells[range]),
        });
    }
    let word = surrounding(&cells, pointed, |cell| !cell.delimits_url());
    let (uri, range) = url_in_word(&cells[word.clone()], pointed.checked_sub(word.start)?)?;
    Some(Link {
        uri,
        spans: spans(&cells[word][range]),
    })
}

fn soft_wrapped_line(content: &TerminalContent, row: usize) -> Vec<LinkCell<'_>> {
    let wraps = |row: usize| {
        content
            .line_metadata
            .get(row)
            .is_some_and(|line| line.wrapped)
    };
    let first = (0..row)
        .rev()
        .take_while(|row| wraps(*row))
        .last()
        .unwrap_or(row);
    let last = (row..content.lines.len())
        .find(|row| !wraps(*row))
        .unwrap_or(content.lines.len().saturating_sub(1));
    content
        .lines
        .iter()
        .enumerate()
        .take(last + 1)
        .skip(first)
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter(|(_, cell)| !cell.wide_spacer)
                .map(move |(column, cell)| LinkCell {
                    row,
                    column,
                    columns: if cell.wide { 2 } else { 1 },
                    text: &cell.text,
                })
        })
        .collect()
}

fn surrounding(
    cells: &[LinkCell<'_>],
    pointed: usize,
    belongs: impl Fn(&LinkCell<'_>) -> bool,
) -> Range<usize> {
    let before = cells[..pointed]
        .iter()
        .rev()
        .take_while(|cell| belongs(cell));
    let after = cells[pointed..].iter().take_while(|cell| belongs(cell));
    pointed - before.count()..pointed + after.count()
}

fn url_in_word(cells: &[LinkCell<'_>], pointed: usize) -> Option<(String, Range<usize>)> {
    let mut offsets = Vec::with_capacity(cells.len());
    let mut word = String::new();
    for cell in cells {
        offsets.push(word.len());
        word.push_str(cell.text);
    }
    let pointed_offset = *offsets.get(pointed)?;
    let (start, prefix) = URL_PREFIXES
        .iter()
        .flat_map(|prefix| word.match_indices(prefix))
        .filter(|(start, _)| *start <= pointed_offset)
        .max()?;
    let url = without_trailing_punctuation(&word[start..]);
    let end = start + url.len();
    if url.len() <= prefix.len() || pointed_offset >= end {
        return None;
    }
    let range = offsets.partition_point(|offset| *offset < start)
        ..offsets.partition_point(|offset| *offset < end);
    Some((url.to_owned(), range))
}

fn without_trailing_punctuation(url: &str) -> &str {
    let mut url = url;
    while let Some(last) = url.chars().next_back() {
        let unmatched = |open: char| url.matches(last).count() > url.matches(open).count();
        let trailing = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' => true,
            ')' => unmatched('('),
            ']' => unmatched('['),
            '}' => unmatched('{'),
            _ => false,
        };
        if !trailing {
            break;
        }
        url = &url[..url.len() - last.len_utf8()];
    }
    url
}

fn spans(cells: &[LinkCell<'_>]) -> Vec<LinkSpan> {
    cells
        .chunk_by(|left, right| left.row == right.row)
        .map(|row| LinkSpan {
            row: row[0].row,
            column: row[0].column,
            columns: row.iter().map(|cell| cell.columns).sum(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ghostty_snapshot::{GhosttySnapshotter, hyperlink_at};
    use libghostty_vt::terminal::ScrollViewport;
    use libghostty_vt::{Terminal, TerminalOptions};

    type FoundLink = (String, Vec<(usize, usize, usize)>);

    fn link(output: &str, row: u16, column: u16) -> Option<FoundLink> {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 40,
            rows: 4,
            max_scrollback: 0,
        })
        .expect("terminal");
        terminal.vt_write(output.as_bytes());
        let content = GhosttySnapshotter::new()
            .expect("snapshotter")
            .snapshot(&terminal)
            .expect("snapshot");
        link_at(&content, MouseGridPosition { row, column }, |position| {
            hyperlink_at(&terminal, position)
        })
        .map(|link| {
            let spans = link.spans.iter();
            (
                link.uri.clone(),
                spans
                    .map(|span| (span.row, span.column, span.columns))
                    .collect(),
            )
        })
    }

    fn found(uri: &str, spans: &[(usize, usize, usize)]) -> Option<FoundLink> {
        Some((uri.to_owned(), spans.to_vec()))
    }

    #[test]
    fn finds_the_url_under_the_pointer_only() {
        let output = "see https://a.dev/x?y=1#z, or http://b.dev";
        assert_eq!(
            link(output, 0, 4),
            found("https://a.dev/x?y=1#z", &[(0, 4, 21)])
        );
        assert_eq!(
            link(output, 0, 24),
            found("https://a.dev/x?y=1#z", &[(0, 4, 21)])
        );
        assert_eq!(link(output, 0, 25), None);
        assert_eq!(link(output, 0, 1), None);
    }

    #[test]
    fn leaves_out_surrounding_punctuation_but_keeps_balanced_brackets() {
        assert_eq!(
            link("(https://a.dev/w_(x)).", 0, 6),
            found("https://a.dev/w_(x)", &[(0, 1, 19)])
        );
        assert_eq!(
            link("[a](https://a.dev),", 0, 10),
            found("https://a.dev", &[(0, 4, 13)])
        );
        assert_eq!(link("https://", 0, 2), None);
    }

    #[test]
    fn follows_a_url_across_soft_wrapped_rows() {
        let url = format!("https://a.dev/{}", "x".repeat(40));
        let output = format!("open {url} now");
        let expected = found(&url, &[(0, 5, 35), (1, 0, 19)]);
        assert_eq!(link(&output, 0, 10), expected);
        assert_eq!(link(&output, 1, 3), expected);
    }

    #[test]
    fn keeps_every_visible_row_of_a_url_that_leaves_the_viewport() {
        let mut terminal = Terminal::new(TerminalOptions {
            cols: 20,
            rows: 2,
            max_scrollback: 1_000_000,
        })
        .expect("terminal");
        terminal.vt_write(format!("https://a.dev/{}", "x".repeat(60)).as_bytes());
        terminal.scroll_viewport(ScrollViewport::Top);
        let content = GhosttySnapshotter::new()
            .expect("snapshotter")
            .snapshot(&terminal)
            .expect("snapshot");
        let link = link_at(&content, MouseGridPosition { row: 0, column: 3 }, |_| None);
        assert_eq!(link.expect("link").spans.len(), 2);
    }

    #[test]
    fn prefers_the_hyperlink_set_by_the_program() {
        let output = "\x1b]8;;https://a.dev/issue/7\x1b\\issue 7\x1b]8;;\x1b\\ text";
        assert_eq!(
            link(output, 0, 3),
            found("https://a.dev/issue/7", &[(0, 0, 7)])
        );
        assert_eq!(link(output, 0, 8), None);
    }
}
