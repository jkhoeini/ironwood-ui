use taffy::prelude::*;

use crate::style::{Align, AlignSelf, Justify, Style as IwStyle};
use crate::val::Val as IwVal;

pub fn to_taffy_style(s: &IwStyle, is_column: bool) -> taffy::style::Style {
    taffy::style::Style {
        display: Display::Flex,
        flex_direction: if is_column {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        size: Size {
            width: convert_dimension(&s.width),
            height: convert_dimension(&s.height),
        },
        min_size: Size {
            width: convert_dimension(&s.min_width),
            height: convert_dimension(&s.min_height),
        },
        max_size: Size {
            width: convert_dimension(&s.max_width),
            height: convert_dimension(&s.max_height),
        },
        padding: Rect {
            top: length(s.padding_top.unwrap_or(s.padding)),
            right: length(s.padding_right.unwrap_or(s.padding)),
            bottom: length(s.padding_bottom.unwrap_or(s.padding)),
            left: length(s.padding_left.unwrap_or(s.padding)),
        },
        margin: Rect {
            top: LengthPercentageAuto::Length(s.margin),
            right: LengthPercentageAuto::Length(s.margin),
            bottom: LengthPercentageAuto::Length(s.margin),
            left: LengthPercentageAuto::Length(s.margin),
        },
        border: Rect {
            top: length(s.border_width),
            right: length(s.border_width),
            bottom: length(s.border_width),
            left: length(s.border_width),
        },
        gap: Size {
            width: LengthPercentage::Length(s.gap),
            height: LengthPercentage::Length(s.gap),
        },
        flex_grow: s.flex_grow,
        flex_shrink: s.flex_shrink,
        flex_basis: convert_dimension(&s.flex_basis),
        align_items: convert_align(s.align_items),
        justify_content: convert_justify(s.justify_content),
        align_self: convert_align_self(s.align_self),
        ..Default::default()
    }
}

fn convert_dimension(v: &IwVal) -> Dimension {
    match v {
        IwVal::Auto => Dimension::Auto,
        IwVal::Px(px) => Dimension::Length(*px),
        IwVal::Percent(pct) => Dimension::Percent(*pct / 100.0),
    }
}

fn length(v: f32) -> LengthPercentage {
    LengthPercentage::Length(v)
}

fn convert_align(a: Align) -> Option<AlignItems> {
    Some(match a {
        Align::Stretch => AlignItems::Stretch,
        Align::Start => AlignItems::FlexStart,
        Align::Center => AlignItems::Center,
        Align::End => AlignItems::FlexEnd,
    })
}

fn convert_justify(j: Justify) -> Option<JustifyContent> {
    Some(match j {
        Justify::Start => JustifyContent::FlexStart,
        Justify::Center => JustifyContent::Center,
        Justify::End => JustifyContent::FlexEnd,
        Justify::SpaceBetween => JustifyContent::SpaceBetween,
        Justify::SpaceAround => JustifyContent::SpaceAround,
        Justify::SpaceEvenly => JustifyContent::SpaceEvenly,
    })
}

fn convert_align_self(a: AlignSelf) -> Option<taffy::style::AlignSelf> {
    match a {
        AlignSelf::Auto => None,
        AlignSelf::Start => Some(taffy::style::AlignSelf::FlexStart),
        AlignSelf::Center => Some(taffy::style::AlignSelf::Center),
        AlignSelf::End => Some(taffy::style::AlignSelf::FlexEnd),
        AlignSelf::Stretch => Some(taffy::style::AlignSelf::Stretch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Style;

    #[test]
    fn val_auto_to_dimension() {
        assert_eq!(convert_dimension(&IwVal::Auto), Dimension::Auto);
    }

    #[test]
    fn val_px_to_dimension() {
        assert_eq!(convert_dimension(&IwVal::Px(200.0)), Dimension::Length(200.0));
    }

    #[test]
    fn val_percent_to_dimension() {
        assert_eq!(
            convert_dimension(&IwVal::Percent(50.0)),
            Dimension::Percent(0.5)
        );
    }

    #[test]
    fn padding_shorthand_expansion() {
        let s = Style::new().padding(16.0);
        let ts = to_taffy_style(&s, false);
        assert_eq!(ts.padding.top, LengthPercentage::Length(16.0));
        assert_eq!(ts.padding.right, LengthPercentage::Length(16.0));
        assert_eq!(ts.padding.bottom, LengthPercentage::Length(16.0));
        assert_eq!(ts.padding.left, LengthPercentage::Length(16.0));
    }

    #[test]
    fn column_vs_row_direction() {
        let s = Style::new();
        let col = to_taffy_style(&s, true);
        assert_eq!(col.flex_direction, FlexDirection::Column);
        let row = to_taffy_style(&s, false);
        assert_eq!(row.flex_direction, FlexDirection::Row);
    }

    #[test]
    fn default_style_roundtrip() {
        let s = Style::new();
        let _ts = to_taffy_style(&s, false); // should not panic
    }

    #[test]
    fn align_and_justify_conversion() {
        assert_eq!(convert_align(Align::Center), Some(AlignItems::Center));
        assert_eq!(
            convert_justify(Justify::SpaceBetween),
            Some(JustifyContent::SpaceBetween)
        );
        assert_eq!(convert_align_self(AlignSelf::Auto), None);
    }
}
