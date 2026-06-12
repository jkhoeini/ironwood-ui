use ironwood_layout::style::Style;

use crate::view_id::ViewId;

pub struct ViewNode {
    pub id: ViewId,
    pub tag: String,
    pub children: Vec<ViewNode>,
    pub style: Style,
    pub text_content: Option<String>,
}

impl ViewNode {
    pub fn new(tag: &str) -> Self {
        Self {
            id: ViewId::next(),
            tag: tag.to_string(),
            children: Vec::new(),
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn with_children(tag: &str, children: Vec<ViewNode>) -> Self {
        Self {
            id: ViewId::next(),
            tag: tag.to_string(),
            children,
            style: Style::new(),
            text_content: None,
        }
    }

    pub fn with_style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn styled(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
        self
    }
}
