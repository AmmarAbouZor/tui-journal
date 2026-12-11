use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::{
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
};

use super::{MarkdownStyles, Prefix, Row, table};

pub fn layout(source: &str, width: u16, styles: &MarkdownStyles) -> Vec<Row> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut events = Parser::new_ext(source, options).peekable();
    let mut body = Body {
        width,
        rows: Vec::new(),
        inline: Inlines::new(styles),
        containers: Vec::new(),
        gap: false,
    };
    while let Some(event) = events.next() {
        // Tight lists can start another block without a paragraph end.
        if matches!(
            event,
            Event::Start(
                Tag::Heading { .. }
                    | Tag::CodeBlock(_)
                    | Tag::BlockQuote(_)
                    | Tag::HtmlBlock
                    | Tag::Paragraph
                    | Tag::Table(_)
            ) | Event::Rule
        ) {
            body.flush();
        }
        match event {
            Event::Start(Tag::Table(alignments)) => {
                let prefix = body.start_line();
                let rows = table::layout(
                    &mut events,
                    &alignments,
                    width,
                    prefix,
                    body.next_id(),
                    &mut body.inline,
                );
                body.rows.extend(rows);
                body.gap = true;
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let heading = match level {
                    HeadingLevel::H1 => styles.heading1,
                    HeadingLevel::H2 => styles.heading2,
                    HeadingLevel::H3 => styles.heading3,
                    HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => styles.subheading,
                };
                body.inline.push_style(heading.overlay());
            }
            Event::Start(Tag::CodeBlock(_)) => body.inline.push_style(styles.code_block.overlay()),
            Event::End(TagEnd::Heading(_) | TagEnd::CodeBlock) => {
                body.inline.styles.pop();
                body.finish_block();
            }
            Event::Start(Tag::HtmlBlock) if matches!(events.peek(), Some(Event::Html(html)) if html.trim_start().starts_with("<!--")) =>
            {
                events.find(|event| matches!(event, Event::End(TagEnd::HtmlBlock)));
            }
            Event::End(TagEnd::Paragraph | TagEnd::HtmlBlock) => body.finish_block(),
            Event::Start(Tag::List(next)) => {
                body.flush();
                body.containers.push(Container::List {
                    next,
                    marker: None,
                    indent: 0,
                });
            }
            Event::Start(Tag::Item) => body.start_item(),
            Event::TaskListMarker(checked) => {
                if checked && let Some(item) = body.inline.styles.last_mut() {
                    *item = item.patch(styles.completed_task.overlay());
                }
                body.inline
                    .text(if checked { "[x] " } else { "[ ] " }.into());
            }
            Event::End(TagEnd::Item) => {
                if let Some(Container::List {
                    marker: Some(_), ..
                }) = body.containers.last()
                {
                    body.finish_line();
                } else {
                    body.flush();
                }
                body.inline.styles.pop();
            }
            Event::End(TagEnd::List(_)) => {
                body.containers.pop();
                body.gap = !matches!(body.containers.last(), Some(Container::List { .. }));
            }
            Event::Start(Tag::BlockQuote(_)) => {
                body.containers.push(Container::Quote);
                body.inline.push_style(styles.quote.overlay());
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                body.finish_block();
                body.containers.pop();
                body.inline.styles.pop();
            }
            Event::Text(text) | Event::Html(text) => {
                for part in text.split_inclusive('\n') {
                    if let Some(line) = part.strip_suffix('\n') {
                        body.inline.text(line.to_owned());
                        body.finish_line();
                    } else {
                        body.inline.text(part.to_owned());
                    }
                }
            }
            Event::Rule => {
                let prefix = body.start_line();
                let rule = "─".repeat(usize::from(width - prefix.width(width)));
                body.rows
                    .push(Row::text(body.next_id(), prefix, rule, width));
                body.gap = true;
            }
            Event::SoftBreak | Event::HardBreak => body.finish_line(),
            event => body.inline.event(event, events.peek()),
        }
    }
    body.flush();
    body.rows
}

struct Body<'a> {
    width: u16,
    rows: Vec<Row>,
    inline: Inlines<'a>,
    containers: Vec<Container>,
    gap: bool,
}

enum Container {
    Quote,
    List {
        next: Option<u64>,
        marker: Option<String>,
        indent: usize,
    },
}

impl Body<'_> {
    fn next_id(&self) -> usize {
        self.rows.last().map_or(0, |row| row.id + 1)
    }

    fn start_item(&mut self) {
        // Scope completed-task styling to this item, including its nested blocks.
        self.inline.push_style(Style::new());
        if let Some(Container::List {
            next,
            marker,
            indent,
        }) = self.containers.last_mut()
        {
            let label = match next {
                Some(number) => {
                    let label = format!("{number}. ");
                    *number += 1;
                    label
                }
                None => "• ".into(),
            };
            *indent = label.chars().count();
            *marker = Some(label);
        }
    }

    fn start_line(&mut self) -> Prefix {
        if self.gap && !self.rows.is_empty() {
            self.rows.push(Row::text(
                self.next_id(),
                Prefix::default(),
                Line::default(),
                self.width,
            ));
        }
        self.gap = false;
        let mut prefix = Prefix::default();
        for container in &mut self.containers {
            match container {
                Container::Quote => {
                    prefix.first.push_str("│ ");
                    prefix.continuation.push_str("│ ");
                }
                Container::List { marker, indent, .. } => {
                    if let Some(label) = marker.take() {
                        prefix.first.push_str(&label);
                    } else {
                        prefix.first.extend(std::iter::repeat_n(' ', *indent));
                    }
                    prefix
                        .continuation
                        .extend(std::iter::repeat_n(' ', *indent));
                }
            }
        }
        prefix
    }

    fn finish_line(&mut self) {
        let prefix = self.start_line();
        let line = std::mem::take(&mut self.inline.line);
        self.rows
            .push(Row::text(self.next_id(), prefix, line, self.width));
    }

    fn flush(&mut self) {
        if !self.inline.line.spans.is_empty() {
            self.finish_line();
        }
    }

    fn finish_block(&mut self) {
        self.flush();
        self.gap = true;
    }
}

pub struct Inlines<'a> {
    pub line: Line<'static>,
    theme: &'a MarkdownStyles,
    styles: Vec<Style>,
}

impl<'a> Inlines<'a> {
    fn new(theme: &'a MarkdownStyles) -> Self {
        Self {
            line: Line::default(),
            theme,
            styles: Vec::new(),
        }
    }

    fn style(&self) -> Style {
        self.styles.last().copied().unwrap_or_default()
    }

    fn push_style(&mut self, style: Style) {
        self.styles.push(self.style().patch(style));
    }

    fn text(&mut self, text: String) {
        self.line.push_span(display_span(text, self.style()));
    }

    pub fn event(&mut self, event: Event<'_>, next: Option<&Event<'_>>) {
        match event {
            Event::InlineHtml(html) if html.starts_with("<!--") => {}
            Event::Text(s) | Event::InlineHtml(s) => self.text(s.into_string()),
            Event::Code(code) => {
                let style = self.style().patch(self.theme.inline_code.overlay());
                self.line.push_span(display_span(code.into_string(), style));
            }
            Event::Start(Tag::Strong) => self.push_style(Style::new().bold()),
            Event::Start(Tag::Emphasis) => self.push_style(Style::new().italic()),
            Event::Start(Tag::Strikethrough) => {
                self.push_style(Style::new().add_modifier(Modifier::CROSSED_OUT))
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                self.push_style(self.theme.link.overlay());
                if matches!(next, Some(Event::End(TagEnd::Link))) {
                    self.text(dest_url.into_string());
                }
            }
            Event::Start(Tag::Image { .. }) => {
                self.push_style(self.theme.link.overlay());
                let empty = matches!(next, Some(Event::End(TagEnd::Image)));
                self.text(if empty { "[Image" } else { "[Image: " }.into());
            }
            Event::End(TagEnd::Image) => {
                self.text("]".into());
                self.styles.pop();
            }
            Event::End(
                TagEnd::Link | TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough,
            ) => {
                self.styles.pop();
            }
            _ => {}
        }
    }
}

fn display_span(text: String, style: Style) -> Span<'static> {
    // Paragraph writes cell symbols directly to the terminal.
    let text = if text.contains(char::is_control) {
        text.replace(char::is_control, " ")
    } else {
        text
    };
    Span::styled(text, style)
}
