fn main() {
    println!("Markdown Notes — run with a platform backend");
}

#[cfg(test)]
mod tests {
    use ironwood_ui::prelude::*;
    use example_markdown_notes::*;
    use std::rc::Rc;
    use ironwood_core::runtime::Runtime;
    use ironwood_backend_mock::{MockBackend, RecordedCall};

    fn mock_cx() -> (Cx, Rc<MockBackend>) {
        Runtime::reset();
        let backend = Rc::new(MockBackend::new());
        let cx = Cx::new(backend.clone(), ViewId::ROOT);
        (cx, backend)
    }

    #[test]
    fn parse_heading() {
        let blocks = parse_markdown("# Hello");
        assert_eq!(blocks, vec![Block::Heading(1, "Hello".to_string())]);
    }

    #[test]
    fn parse_bold_inline() {
        let spans = parse_inline("hello **world** end");
        assert_eq!(spans, vec![
            Span::Plain("hello ".into()),
            Span::Bold("world".into()),
            Span::Plain(" end".into()),
        ]);
    }

    #[test]
    fn parse_code_inline() {
        let spans = parse_inline("use `let x = 1` here");
        assert_eq!(spans, vec![
            Span::Plain("use ".into()),
            Span::Code("let x = 1".into()),
            Span::Plain(" here".into()),
        ]);
    }

    #[test]
    fn parse_list_items() {
        let blocks = parse_markdown("- first\n- second");
        assert_eq!(blocks.len(), 2);
        assert!(matches!(&blocks[0], Block::ListItem(_)));
        assert!(matches!(&blocks[1], Block::ListItem(_)));
    }

    #[test]
    fn parse_code_block() {
        let blocks = parse_markdown("```\nlet x = 1;\nlet y = 2;\n```");
        assert_eq!(blocks, vec![Block::CodeBlock("let x = 1;\nlet y = 2;".into())]);
    }

    #[test]
    fn parse_mixed_document() {
        let md = "# Title\n\nSome **text** here.\n\n- item one\n- item `two`\n\n```\ncode\n```";
        let blocks = parse_markdown(md);
        assert_eq!(blocks.len(), 5);
        assert!(matches!(&blocks[0], Block::Heading(1, _)));
        assert!(matches!(&blocks[1], Block::Paragraph(_)));
        assert!(matches!(&blocks[2], Block::ListItem(_)));
        assert!(matches!(&blocks[3], Block::ListItem(_)));
        assert!(matches!(&blocks[4], Block::CodeBlock(_)));
    }

    #[test]
    fn app_mounts_with_initial_notes() {
        let (cx, backend) = mock_cx();
        let _root = app(&cx);

        let calls = backend.calls();
        let text_creates: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::CreateView { tag, .. } if tag == "text"))
            .collect();
        assert!(text_creates.len() >= 3, "Should create text views for header + note content");
    }

    #[test]
    fn note_editor_shows_preview() {
        let (cx, backend) = mock_cx();
        let note = Note {
            id: 1,
            title: "Test".into(),
            body: "# Heading\n\n**Bold** text".into(),
        };
        let _node = note_editor(&cx, &note);

        let calls = backend.calls();
        let set_props: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c, RecordedCall::SetProp { key, .. } if key == "text"))
            .collect();
        assert!(set_props.len() >= 2, "Should set text props for note ID and preview: {set_props:?}");
    }
}
