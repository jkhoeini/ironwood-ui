use ironwood::prelude::*;

#[derive(Clone, Debug)]
pub struct Note {
    pub id: u32,
    pub title: String,
    pub body: String,
}

pub fn parse_inline(text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut current = String::new();

    while let Some((i, ch)) = chars.next() {
        match ch {
            '*' if chars.peek().is_some_and(|&(_, c)| c == '*') => {
                chars.next();
                if !current.is_empty() {
                    spans.push(Span::Plain(std::mem::take(&mut current)));
                }
                let start = chars.peek().map_or(text.len(), |&(j, _)| j);
                let mut bold = String::new();
                while let Some(&(_, c)) = chars.peek() {
                    if c == '*' {
                        chars.next();
                        if chars.peek().is_some_and(|&(_, c2)| c2 == '*') {
                            chars.next();
                            break;
                        }
                        bold.push('*');
                    } else {
                        bold.push(c);
                        chars.next();
                    }
                }
                let _ = (i, start);
                spans.push(Span::Bold(bold));
            }
            '`' => {
                if !current.is_empty() {
                    spans.push(Span::Plain(std::mem::take(&mut current)));
                }
                let mut code = String::new();
                for (_, c) in chars.by_ref() {
                    if c == '`' {
                        break;
                    }
                    code.push(c);
                }
                spans.push(Span::Code(code));
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        spans.push(Span::Plain(current));
    }
    spans
}

#[derive(Debug, Clone, PartialEq)]
pub enum Span {
    Plain(String),
    Bold(String),
    Code(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading(u8, String),
    Paragraph(Vec<Span>),
    ListItem(Vec<Span>),
    CodeBlock(String),
}

pub fn parse_markdown(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if line.starts_with("```") {
            let mut code = String::new();
            i += 1;
            while i < lines.len() && !lines[i].starts_with("```") {
                if !code.is_empty() {
                    code.push('\n');
                }
                code.push_str(lines[i]);
                i += 1;
            }
            blocks.push(Block::CodeBlock(code));
            i += 1;
            continue;
        }

        if let Some(rest) = line.strip_prefix("### ") {
            blocks.push(Block::Heading(3, rest.to_string()));
        } else if let Some(rest) = line.strip_prefix("## ") {
            blocks.push(Block::Heading(2, rest.to_string()));
        } else if let Some(rest) = line.strip_prefix("# ") {
            blocks.push(Block::Heading(1, rest.to_string()));
        } else if let Some(rest) = line.strip_prefix("- ") {
            blocks.push(Block::ListItem(parse_inline(rest)));
        } else if !line.is_empty() {
            blocks.push(Block::Paragraph(parse_inline(line)));
        }

        i += 1;
    }

    blocks
}

pub fn note_editor(cx: &Cx, note: &Note) -> ViewNode {
    let title = cx.signal(note.title.clone());
    let body = cx.signal(note.body.clone());

    let preview_blocks = cx.memo({
        let body = body;
        move || parse_markdown(&body.get())
    });

    let preview_text = cx.memo(move || {
        let blocks = preview_blocks.get();
        let mut out = String::new();
        for block in &blocks {
            match block {
                Block::Heading(level, text) => {
                    for _ in 0..*level {
                        out.push('#');
                    }
                    out.push(' ');
                    out.push_str(text);
                    out.push('\n');
                }
                Block::Paragraph(spans) | Block::ListItem(spans) => {
                    if matches!(block, Block::ListItem(_)) {
                        out.push_str("\u{2022} ");
                    }
                    for span in spans {
                        match span {
                            Span::Plain(t) | Span::Bold(t) | Span::Code(t) => out.push_str(t),
                        }
                    }
                    out.push('\n');
                }
                Block::CodeBlock(code) => {
                    out.push_str("\u{2503} ");
                    out.push_str(code);
                    out.push('\n');
                }
            }
        }
        out
    });

    cx.v_stack(vec![
        cx.text(format!("Note #{}", note.id))
            .styled(|s| s.font_size(12.0).font_weight(600).opacity(0.5)),
        cx.text_field(title, "Title"),
        cx.text_field(body, "Write markdown..."),
        cx.text("Preview").styled(|s| s.font_size(11.0).font_weight(500).opacity(0.4)),
        cx.text(preview_text).styled(|s| s.font_size(13.0)),
        cx.divider(),
    ]).styled(|s| s.gap(6.0))
}

pub fn app(cx: &Cx) -> ViewNode {
    let next_id = cx.signal(3u32);
    let notes = cx.signal(vec![
        Note { id: 1, title: "Welcome".into(), body: "# Hello\n\nThis is **bold** and `code`.".into() },
        Note { id: 2, title: "Todo".into(), body: "- Buy groceries\n- Write code\n- **Ship it**".into() },
    ]);

    let add_note = move || {
        let id = next_id.get();
        next_id.set(id + 1);
        notes.update_mut(|list| {
            list.push(Note { id, title: String::new(), body: String::new() });
        });
    };

    cx.v_stack(vec![
        cx.h_stack(vec![
            cx.text("Markdown Notes")
                .styled(|s| s.font_size(20.0).font_weight(700).flex_grow(1.0)),
            cx.button("New Note", add_note),
        ]).styled(|s| s.align_items(Align::Center)),
        cx.divider(),
        cx.for_each(
            move || notes.get(),
            |n| n.id,
            |cx, note| note_editor(cx, note),
        ).styled(|s| s.gap(8.0)),
    ]).styled(|s| s.padding(20.0).padding_top(48.0).gap(12.0).flex_grow(1.0))
}
