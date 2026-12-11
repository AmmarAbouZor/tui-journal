use pulldown_cmark::{Alignment, Event, TagEnd};
use ratatui::{
    layout,
    style::Stylize,
    text::Line,
    widgets::{Paragraph, Wrap},
};

use super::{Prefix, Row, markdown::Inlines};

// A vertical rule with one space on either side.
pub const GUTTER: u16 = 3;

pub fn layout<'a>(
    events: &mut std::iter::Peekable<impl Iterator<Item = Event<'a>>>,
    alignments: &[Alignment],
    width: u16,
    prefix: Prefix,
    first_id: usize,
    inline: &mut Inlines,
) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut cells = Vec::new();
    while let Some(event) = events.next() {
        match event {
            Event::End(TagEnd::TableCell) => cells.push(std::mem::take(&mut inline.line)),
            Event::End(TagEnd::TableRow | TagEnd::TableHead) => {
                rows.push(std::mem::take(&mut cells))
            }
            Event::End(TagEnd::Table) => break,
            event => inline.event(event, events.peek()),
        }
    }
    let Some(headers) = rows.first() else {
        return Vec::new();
    };
    let available = width - prefix.width(width);
    let Some(widths) = column_widths(headers, &rows, available) else {
        return labeled_rows(rows, width, prefix, first_id);
    };
    rows.into_iter()
        .enumerate()
        .map(|(i, row)| {
            let columns = row
                .into_iter()
                .zip(&widths)
                .zip(alignments)
                .map(|((cell, width), alignment)| {
                    let alignment = match alignment {
                        Alignment::None | Alignment::Left => layout::Alignment::Left,
                        Alignment::Center => layout::Alignment::Center,
                        Alignment::Right => layout::Alignment::Right,
                    };
                    let cell = if i == 0 { cell.bold() } else { cell };
                    let paragraph = Paragraph::new(cell)
                        .alignment(alignment)
                        .wrap(Wrap { trim: true });
                    (*width, paragraph)
                })
                .collect();
            Row::new(first_id + i, prefix.for_row(i), columns)
        })
        .collect()
}

fn column_widths(headers: &[Line], rows: &[Vec<Line>], width: u16) -> Option<Vec<u16>> {
    // Two columns of terminal space also leave room for a wide grapheme in a body cell.
    let mut widths: Vec<_> = headers.iter().map(|cell| cell.width().max(2)).collect();
    let gutters = usize::from(GUTTER) * widths.len().saturating_sub(1);
    let mut remaining = usize::from(width).checked_sub(gutters + widths.iter().sum::<usize>())?;
    let mut desired = widths.clone();
    for row in rows {
        for (max, cell) in desired.iter_mut().zip(row) {
            *max = (*max).max(cell.width());
        }
    }
    // Share spare width among columns that can use it before wrapping long cells.
    while remaining > 0 {
        let before = remaining;
        for (width, max) in widths.iter_mut().zip(&desired) {
            if *width < *max {
                *width += 1;
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        if before == remaining {
            break;
        }
    }
    Some(widths.into_iter().map(|w| w as u16).collect())
}

fn labeled_rows(
    rows: Vec<Vec<Line<'static>>>,
    width: u16,
    prefix: Prefix,
    first_id: usize,
) -> Vec<Row> {
    let mut rows = rows.into_iter();
    let headers = rows.next().unwrap_or_default();
    if rows.len() == 0 {
        let labels: Vec<_> = headers.into_iter().map(|cell| cell.bold()).collect();
        return vec![Row::text(first_id, prefix, labels, width)];
    }

    // One logical row per record keeps anchors stable across the two table layouts.
    let count = rows.len();
    rows.enumerate()
        .map(|(index, row)| {
            let mut lines = Vec::with_capacity(headers.len() + 1);
            for (i, (header, cell)) in headers.iter().zip(row).enumerate() {
                let mut line = if header.width() == 0 {
                    Line::from(format!("Column {}", i + 1))
                } else {
                    header.clone()
                };
                line.push_span(": ");
                for span in &mut line.spans {
                    span.style = span.style.bold();
                }
                line.spans.extend(cell.spans);
                lines.push(line);
            }
            if index + 1 < count {
                lines.push(Line::default());
            }
            Row::text(first_id + index + 1, prefix.for_row(index), lines, width)
        })
        .collect()
}
