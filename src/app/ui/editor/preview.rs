use crossterm::event::{KeyCode, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Rect, Size},
    text::Text,
    widgets::{Paragraph, ScrollbarState, Wrap},
};

use crate::app::{keymap::Input, ui::themes::MarkdownStyles};

mod markdown;
mod table;

pub struct Preview {
    source: String,
    rows: Vec<Row>,
    viewport: Size,
    offset: usize,
    max_offset: usize,
    position: ReadingPosition,
}

// Keep the user's anchor even when a wider layout fits on one screen.
enum ReadingPosition {
    Top,
    End,
    Row {
        id: usize,
        skip: usize,
        height: usize,
    },
}

struct Row {
    id: usize,
    start: usize,
    height: usize,
    prefix: Prefix,
    columns: Box<[(u16, Paragraph<'static>)]>,
}

#[derive(Clone, Default)]
struct Prefix {
    first: String,
    continuation: String,
}

impl Preview {
    pub fn new(source: String) -> Self {
        Self {
            source,
            rows: Vec::new(),
            viewport: Size::default(),
            offset: 0,
            max_offset: 0,
            position: ReadingPosition::Top,
        }
    }

    pub fn handle_input(&mut self, input: &Input) {
        let page = usize::from(self.viewport.height);
        let offset = match (input.key_code, input.modifiers) {
            (KeyCode::Char('G'), KeyModifiers::SHIFT | KeyModifiers::NONE)
            | (KeyCode::End, KeyModifiers::NONE) => {
                self.position = ReadingPosition::End;
                self.offset = self.max_offset;
                return;
            }
            (KeyCode::Home | KeyCode::Char('g'), KeyModifiers::NONE) => 0,
            (KeyCode::Up | KeyCode::Char('k'), KeyModifiers::NONE) => self.offset.saturating_sub(1),
            (KeyCode::Down | KeyCode::Char('j'), KeyModifiers::NONE) => {
                self.offset.saturating_add(1)
            }
            (KeyCode::PageUp, KeyModifiers::NONE) => self.offset.saturating_sub(page),
            (KeyCode::PageDown, KeyModifiers::NONE) => self.offset.saturating_add(page),
            _ => return,
        };
        self.offset = offset.min(self.max_offset);
        self.position = if self.offset == 0 {
            ReadingPosition::Top
        } else if self.offset == self.max_offset {
            ReadingPosition::End
        } else {
            let row = &self.rows[self.first_visible()];
            ReadingPosition::Row {
                id: row.id,
                skip: self.offset - row.start,
                height: row.height,
            }
        };
    }

    fn first_visible(&self) -> usize {
        self.rows
            .partition_point(|row| row.start + row.height <= self.offset)
    }

    pub fn scrollbar(&self) -> Option<ScrollbarState> {
        (self.max_offset > 0).then(|| {
            ScrollbarState::new(self.max_offset + 1)
                .viewport_content_length(usize::from(self.viewport.height))
                .position(self.offset)
        })
    }

    fn resize(&mut self, viewport: Size, styles: &MarkdownStyles) {
        if self.viewport.width != viewport.width {
            self.rows = markdown::layout(&self.source, viewport.width, styles);
            let mut start = 0;
            for row in &mut self.rows {
                row.start = start;
                start += row.height;
            }
        }
        self.viewport = viewport;
        let height = self.rows.last().map_or(0, |row| row.start + row.height);
        self.max_offset = height.saturating_sub(usize::from(viewport.height));
        self.offset = match self.position {
            ReadingPosition::Top => 0,
            ReadingPosition::End => self.max_offset,
            ReadingPosition::Row { id, skip, height } => {
                let index = self.rows.partition_point(|row| row.id < id);
                self.rows.get(index).map_or(self.max_offset, |row| {
                    let within = if row.id == id {
                        skip * row.height / height
                    } else {
                        0
                    };
                    (row.start + within).min(self.max_offset)
                })
            }
        };
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, styles: &MarkdownStyles) {
        if area.is_empty() {
            return;
        }
        if self.viewport != area.as_size() {
            self.resize(area.as_size(), styles);
        }
        let first = self.first_visible();
        let mut y = area.y;
        for row in &mut self.rows[first..] {
            let skip = self.offset.saturating_sub(row.start);
            let height = (row.height - skip).min(usize::from(area.bottom() - y)) as u16;
            row.render(
                frame,
                Rect::new(area.x, y, area.width, height),
                skip,
                styles,
            );
            y += height;
            if y == area.bottom() {
                break;
            }
        }
    }
}

impl Prefix {
    fn width(&self, width: u16) -> u16 {
        // Markers are single-cell characters. Leave room for a wide grapheme.
        self.continuation
            .chars()
            .count()
            .min(usize::from(width.saturating_sub(2))) as u16
    }

    fn for_row(&self, index: usize) -> Self {
        if index == 0 {
            self.clone()
        } else {
            Self {
                first: self.continuation.clone(),
                continuation: self.continuation.clone(),
            }
        }
    }
}

impl Row {
    fn text(id: usize, prefix: Prefix, text: impl Into<Text<'static>>, width: u16) -> Self {
        let paragraph = Paragraph::new(text).wrap(Wrap { trim: false });
        let available = width - prefix.width(width);
        Self::new(id, prefix, Box::new([(available, paragraph)]))
    }

    fn new(id: usize, prefix: Prefix, columns: Box<[(u16, Paragraph<'static>)]>) -> Self {
        let height = columns
            .iter()
            .map(|(width, cell)| cell.line_count(*width))
            .max()
            .unwrap_or(1);
        Self {
            id,
            prefix,
            height,
            start: 0,
            columns,
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, skip: usize, styles: &MarkdownStyles) {
        let indent = self.prefix.width(area.width);
        if indent > 0 {
            for y in area.y..area.bottom() {
                let prefix = if y == area.y && skip == 0 {
                    &self.prefix.first
                } else {
                    &self.prefix.continuation
                };
                frame.buffer_mut().set_stringn(
                    area.x,
                    y,
                    prefix,
                    usize::from(indent),
                    styles.marker,
                );
            }
        }
        let mut x = area.x + indent;
        for (i, (width, cell)) in self.columns.iter_mut().enumerate() {
            if i != 0 {
                for y in area.y..area.bottom() {
                    frame.buffer_mut()[(x + 1, y)].set_char('│');
                }
                x += table::GUTTER;
            }
            let cell_area = Rect::new(x, area.y, *width, area.height);
            *cell = std::mem::take(cell).scroll((skip.try_into().unwrap_or(u16::MAX), 0));
            frame.render_widget(&*cell, cell_area);
            x += *width;
        }
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyModifiers;
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, style::Modifier};

    use super::*;

    fn draw(preview: &mut Preview, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|f| preview.render(f, f.area(), &MarkdownStyles::default()))
            .unwrap()
            .buffer
            .clone()
    }

    fn row(buffer: &Buffer, y: u16) -> String {
        (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
            .trim_end()
            .to_owned()
    }

    #[test]
    fn control_characters_render_as_spaces() {
        let mut preview = Preview::new(
            "A&#7;B `C\u{1b}D` [link](a&#7;b)\n\n| Data |\n| --- |\n| E\u{85}F |".into(),
        );
        let buffer = draw(&mut preview, 40, 4);
        assert_eq!(row(&buffer, 0), "A B C D link");
        assert_eq!(row(&buffer, 3), "E F");
    }

    #[test]
    fn nested_markers_follow_wrapping_and_scrolling() {
        let mut preview = Preview::new("> 10. alpha beta gamma\n> 11. next".into());
        let buffer = draw(&mut preview, 12, 2);
        assert_eq!(row(&buffer, 0), "│ 10. alpha");
        assert_eq!(row(&buffer, 1), "│     beta");

        preview.handle_input(&Input::new(KeyCode::PageDown, KeyModifiers::NONE));
        let buffer = draw(&mut preview, 12, 2);
        assert_eq!(row(&buffer, 0), "│     gamma");
        assert_eq!(row(&buffer, 1), "│ 11. next");
    }

    #[test]
    fn nested_tables_and_rules_use_the_space_inside_the_quote() {
        let mut preview =
            Preview::new("> | Key | Value |\n> | --- | --- |\n> | a | b |\n>\n> ---".into());
        let wide = draw(&mut preview, 13, 4);
        assert_eq!(row(&wide, 0), "│ Key │ Value");
        assert_eq!(row(&wide, 1), "│ a   │ b");
        assert_eq!(row(&wide, 3), "│ ───────────");
        let narrow = draw(&mut preview, 12, 4);
        assert_eq!(row(&narrow, 0), "│ Key: a");
        assert_eq!(row(&narrow, 1), "│ Value: b");
    }

    #[test]
    fn links_images_and_comments_keep_readable_labels() {
        let mut preview = Preview::new(
            "<!-- hidden\ncomment -->\n**[docs](url)** <!--note-->[![chart](pic)](target) ![](empty)\n<https://example.org> [](file)".into()
        );
        let buffer = draw(&mut preview, 40, 2);
        assert_eq!(row(&buffer, 0), "docs [Image: chart] [Image]");
        assert!(
            buffer[(0, 0)]
                .modifier
                .contains(Modifier::BOLD | Modifier::UNDERLINED)
        );
        assert_eq!(row(&buffer, 1), "https://example.org file");
    }

    #[test]
    fn heading_and_completed_task_styles_do_not_leak() {
        let mut preview = Preview::new("# Day\n## Plan\n\n- [x] **done**\n- [ ] next".into());
        let buffer = draw(&mut preview, 30, 6);
        assert!(buffer[(0, 0)].modifier.contains(Modifier::UNDERLINED));
        assert!(!buffer[(0, 2)].modifier.contains(Modifier::UNDERLINED));
        assert!(
            buffer[(6, 4)]
                .modifier
                .contains(Modifier::CROSSED_OUT | Modifier::BOLD)
        );
        assert!(
            !buffer[(6, 5)]
                .modifier
                .intersects(Modifier::CROSSED_OUT | Modifier::BOLD)
        );
    }

    #[test]
    fn nested_blocks_preserve_list_lines() {
        for block in ["> after", "# after", "```\n  after\n  ```"] {
            let mut preview = Preview::new(format!("- before\n  {block}"));
            let buffer = draw(&mut preview, 20, 2);
            assert_eq!(row(&buffer, 0), "• before");
            assert!(row(&buffer, 1).ends_with("after"));
        }

        let mut preview = Preview::new("- ```\n  first\n  ```".into());
        assert_eq!(row(&draw(&mut preview, 20, 1), 0), "• first");
    }

    #[test]
    fn single_newline_breaks_the_line_not_the_paragraph() {
        let mut preview = Preview::new("first paragraph\n\nnow what what\nthe what".into());
        let buffer = draw(&mut preview, 32, 4);
        assert_eq!(row(&buffer, 1), "");
        assert_eq!(row(&buffer, 2), "now what what");
        assert_eq!(row(&buffer, 3), "the what");
    }

    #[test]
    fn table_keeps_inline_styles_and_following_blocks_separate() {
        let mut preview = Preview::new(
            "| 品名 | Qty |\n| :---: | ---: |\n| ***茶*** | 2 |\n\n- [x] packed `tea`".into(),
        );
        let buffer = draw(&mut preview, 24, 5);
        assert_eq!(buffer[(1, 1)].symbol(), "茶");
        assert!(
            buffer[(1, 1)]
                .modifier
                .contains(Modifier::BOLD | Modifier::ITALIC)
        );
        assert_eq!(buffer[(5, 1)].symbol(), "│");
        assert_eq!(row(&buffer, 3), "• [x] packed tea");
        assert!(
            !buffer[(0, 3)]
                .modifier
                .intersects(Modifier::BOLD | Modifier::ITALIC)
        );
    }

    #[test]
    fn resize_preserves_the_visible_record_and_end_position() {
        let mut preview = Preview::new(
            "| Key | Value |\n| --- | --- |\n| a | one |\n| b | two |\n| c | three |\n| d | four |"
                .into(),
        );
        draw(&mut preview, 20, 2);
        preview.handle_input(&Input::new(KeyCode::PageDown, KeyModifiers::NONE));
        let narrow = draw(&mut preview, 10, 2);
        assert_eq!(row(&narrow, 0), "Key: b");
        let wide = draw(&mut preview, 20, 2);
        assert_eq!(row(&wide, 0), "b   │ two");

        preview.handle_input(&Input::new(KeyCode::Char('G'), KeyModifiers::SHIFT));
        draw(&mut preview, 24, 10);
        let narrow = draw(&mut preview, 10, 2);
        assert_eq!(row(&narrow, 1), "four");
        preview.handle_input(&Input::new(KeyCode::Char('g'), KeyModifiers::NONE));
        assert_eq!(row(&draw(&mut preview, 20, 2), 0), "Key │ Value");
    }

    #[test]
    fn table_scrolls_through_wrapped_cells_and_reflows_on_resize() {
        let mut preview = Preview::new("| Day | Count | Note |\n| --- | ---: | --- |\n| Mo | 3 | **green** moss grew |\n| Tu | 12 | dry |".into());
        let wide = draw(&mut preview, 24, 2);
        assert_eq!(row(&wide, 0), "Day │ Count │ Note");
        assert_eq!(row(&wide, 1), "Mo  │     3 │ green moss");
        assert!(wide[(14, 1)].modifier.contains(Modifier::BOLD));

        preview.handle_input(&Input::new(KeyCode::End, KeyModifiers::NONE));
        let bottom = draw(&mut preview, 24, 2);
        assert_eq!(row(&bottom, 0), "    │       │ grew");
        assert_eq!(row(&bottom, 1), "Tu  │    12 │ dry");

        preview.handle_input(&Input::new(KeyCode::Home, KeyModifiers::NONE));
        let narrow = draw(&mut preview, 14, 12);
        assert_eq!(row(&narrow, 0), "Day: Mo");
        assert_eq!(row(&narrow, 1), "Count: 3");
        assert_eq!(row(&narrow, 2), "Note: green");
        assert_eq!(row(&narrow, 3), "moss grew");
        assert_eq!(row(&narrow, 7), "Note: dry");
    }
}
