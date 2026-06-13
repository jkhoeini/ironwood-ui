use crate::color::Color;
use crate::val::Val;

#[derive(Debug, Clone)]
pub struct Style {
    pub padding: f32,
    pub padding_top: Option<f32>,
    pub padding_right: Option<f32>,
    pub padding_bottom: Option<f32>,
    pub padding_left: Option<f32>,
    pub margin: f32,
    pub gap: f32,
    pub width: Val,
    pub height: Val,
    pub min_width: Val,
    pub min_height: Val,
    pub max_width: Val,
    pub max_height: Val,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Val,
    pub align_items: Align,
    pub justify_content: Justify,
    pub align_self: AlignSelf,
    pub background: Option<Color>,
    pub color: Option<Color>,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub font_family: Option<String>,
    pub border_radius: f32,
    pub border_width: f32,
    pub border_color: Option<Color>,
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlignSelf {
    #[default]
    Auto,
    Start,
    Center,
    End,
    Stretch,
}

impl Default for Style {
    fn default() -> Self {
        Self::new()
    }
}

impl Style {
    pub fn new() -> Self {
        Self {
            padding: 0.0,
            padding_top: None,
            padding_right: None,
            padding_bottom: None,
            padding_left: None,
            margin: 0.0,
            gap: 0.0,
            width: Val::Auto,
            height: Val::Auto,
            min_width: Val::Auto,
            min_height: Val::Auto,
            max_width: Val::Auto,
            max_height: Val::Auto,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: Val::Auto,
            align_items: Align::default(),
            justify_content: Justify::default(),
            align_self: AlignSelf::default(),
            background: None,
            color: None,
            font_size: None,
            font_weight: None,
            italic: false,
            underline: false,
            strikethrough: false,
            font_family: None,
            border_radius: 0.0,
            border_width: 0.0,
            border_color: None,
            opacity: 1.0,
        }
    }

    pub fn padding(mut self, v: f32) -> Self { self.padding = v; self }
    pub fn padding_top(mut self, v: f32) -> Self { self.padding_top = Some(v); self }
    pub fn padding_right(mut self, v: f32) -> Self { self.padding_right = Some(v); self }
    pub fn padding_bottom(mut self, v: f32) -> Self { self.padding_bottom = Some(v); self }
    pub fn padding_left(mut self, v: f32) -> Self { self.padding_left = Some(v); self }
    pub fn padding_horizontal(mut self, v: f32) -> Self { self.padding_left = Some(v); self.padding_right = Some(v); self }
    pub fn padding_vertical(mut self, v: f32) -> Self { self.padding_top = Some(v); self.padding_bottom = Some(v); self }
    pub fn margin(mut self, v: f32) -> Self { self.margin = v; self }
    pub fn gap(mut self, v: f32) -> Self { self.gap = v; self }
    pub fn width(mut self, v: Val) -> Self { self.width = v; self }
    pub fn height(mut self, v: Val) -> Self { self.height = v; self }
    pub fn min_width(mut self, v: Val) -> Self { self.min_width = v; self }
    pub fn min_height(mut self, v: Val) -> Self { self.min_height = v; self }
    pub fn max_width(mut self, v: Val) -> Self { self.max_width = v; self }
    pub fn max_height(mut self, v: Val) -> Self { self.max_height = v; self }
    pub fn flex_grow(mut self, v: f32) -> Self { self.flex_grow = v; self }
    pub fn flex_shrink(mut self, v: f32) -> Self { self.flex_shrink = v; self }
    pub fn flex_basis(mut self, v: Val) -> Self { self.flex_basis = v; self }
    pub fn align_items(mut self, v: Align) -> Self { self.align_items = v; self }
    pub fn justify_content(mut self, v: Justify) -> Self { self.justify_content = v; self }
    pub fn align_self(mut self, v: AlignSelf) -> Self { self.align_self = v; self }
    pub fn background(mut self, v: Color) -> Self { self.background = Some(v); self }
    pub fn color(mut self, v: Color) -> Self { self.color = Some(v); self }
    pub fn font_size(mut self, v: f32) -> Self { self.font_size = Some(v); self }
    pub fn font_weight(mut self, v: u16) -> Self { self.font_weight = Some(v); self }
    pub fn italic(mut self) -> Self { self.italic = true; self }
    pub fn underline(mut self) -> Self { self.underline = true; self }
    pub fn strikethrough(mut self) -> Self { self.strikethrough = true; self }
    pub fn font_family(mut self, v: impl Into<String>) -> Self { self.font_family = Some(v.into()); self }
    pub fn border_radius(mut self, v: f32) -> Self { self.border_radius = v; self }
    pub fn border_width(mut self, v: f32) -> Self { self.border_width = v; self }
    pub fn border_color(mut self, v: Color) -> Self { self.border_color = Some(v); self }
    pub fn opacity(mut self, v: f32) -> Self { self.opacity = v; self }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_chains() {
        let s = Style::new()
            .padding(16.0)
            .gap(8.0)
            .background(Color::hex("#1a1a2e"))
            .flex_grow(1.0);

        assert_eq!(s.padding, 16.0);
        assert_eq!(s.gap, 8.0);
        assert_eq!(s.flex_grow, 1.0);
        assert!(s.background.is_some());
    }

    #[test]
    fn width_variants() {
        let s = Style::new().width(Val::Px(200.0));
        assert_eq!(s.width, Val::Px(200.0));

        let s = Style::new().width(Val::Percent(50.0));
        assert_eq!(s.width, Val::Percent(50.0));
    }
}
