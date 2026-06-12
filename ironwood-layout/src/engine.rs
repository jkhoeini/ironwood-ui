use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use taffy::prelude::*;

use crate::convert::to_taffy_style;
use crate::style::Style as IwStyle;

pub struct TextContext {
    pub text: String,
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Frame {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    };
}

#[derive(Hash, Eq, PartialEq, Clone)]
struct MeasureCacheKey {
    text_hash: u64,
    font_family_hash: u64,
    font_size_bits: u32,
    font_weight: u16,
    max_width_bucket: u32,
}

pub struct LayoutEngine {
    taffy: TaffyTree<TextContext>,
    view_to_node: HashMap<u64, NodeId>,
    node_to_view: HashMap<NodeId, u64>,
    prev_frames: HashMap<u64, Frame>,
    measure_cache: HashMap<MeasureCacheKey, (f32, f32)>,
}

impl LayoutEngine {
    pub fn new() -> Self {
        Self {
            taffy: TaffyTree::new(),
            view_to_node: HashMap::new(),
            node_to_view: HashMap::new(),
            prev_frames: HashMap::new(),
            measure_cache: HashMap::new(),
        }
    }

    pub fn add_leaf(
        &mut self,
        view_id: u64,
        style: &IwStyle,
        text_context: Option<TextContext>,
    ) {
        let taffy_style = to_taffy_style(style, false);
        let node = if let Some(ctx) = text_context {
            self.taffy
                .new_leaf_with_context(taffy_style, ctx)
                .unwrap()
        } else {
            self.taffy.new_leaf(taffy_style).unwrap()
        };
        self.view_to_node.insert(view_id, node);
        self.node_to_view.insert(node, view_id);
    }

    pub fn add_container(
        &mut self,
        view_id: u64,
        style: &IwStyle,
        is_column: bool,
        child_view_ids: &[u64],
    ) {
        let taffy_style = to_taffy_style(style, is_column);
        let child_nodes: Vec<NodeId> = child_view_ids
            .iter()
            .map(|id| self.view_to_node[id])
            .collect();
        let node = self
            .taffy
            .new_with_children(taffy_style, &child_nodes)
            .unwrap();
        self.view_to_node.insert(view_id, node);
        self.node_to_view.insert(node, view_id);
    }

    pub fn update_style(&mut self, view_id: u64, style: &IwStyle, is_column: bool) {
        let node = self.view_to_node[&view_id];
        self.taffy
            .set_style(node, to_taffy_style(style, is_column))
            .unwrap();
    }

    pub fn update_text(&mut self, view_id: u64, text: String) {
        let Some(&node) = self.view_to_node.get(&view_id) else {
            return;
        };
        if let Some(ctx) = self.taffy.get_node_context_mut(node) {
            // Evict stale measure cache entry for the old text
            let old_key = MeasureCacheKey {
                text_hash: hash_text(&ctx.text),
                font_family_hash: hash_text(&ctx.font_family),
                font_size_bits: ctx.font_size.to_bits(),
                font_weight: ctx.font_weight,
                max_width_bucket: 0,
            };
            self.measure_cache.retain(|k, _| {
                k.text_hash != old_key.text_hash
                    || k.font_family_hash != old_key.font_family_hash
                    || k.font_size_bits != old_key.font_size_bits
                    || k.font_weight != old_key.font_weight
            });
            ctx.text = text;
        }
        let _ = self.taffy.mark_dirty(node);
    }

    pub fn has_node(&self, view_id: u64) -> bool {
        self.view_to_node.contains_key(&view_id)
    }

    pub fn insert_child(&mut self, parent_view_id: u64, child_view_id: u64, index: usize) {
        let Some(&parent_node) = self.view_to_node.get(&parent_view_id) else {
            return;
        };
        let Some(&child_node) = self.view_to_node.get(&child_view_id) else {
            return;
        };
        let _ = self.taffy.insert_child_at_index(parent_node, index, child_node);
    }

    pub fn remove_child(&mut self, parent_view_id: u64, child_view_id: u64) {
        let Some(&parent_node) = self.view_to_node.get(&parent_view_id) else {
            return;
        };
        let Some(&child_node) = self.view_to_node.get(&child_view_id) else {
            return;
        };
        let _ = self.taffy.remove_child(parent_node, child_node);
    }

    pub fn set_children(&mut self, parent_view_id: u64, child_view_ids: &[u64]) {
        let Some(&parent_node) = self.view_to_node.get(&parent_view_id) else {
            return;
        };
        let child_nodes: Vec<NodeId> = child_view_ids
            .iter()
            .filter_map(|id| self.view_to_node.get(id).copied())
            .collect();
        let _ = self.taffy.set_children(parent_node, &child_nodes);
    }

    pub fn remove(&mut self, view_id: u64) {
        if let Some(node) = self.view_to_node.remove(&view_id) {
            if let Some(ctx) = self.taffy.get_node_context(node) {
                let text_hash = hash_text(&ctx.text);
                let font_family_hash = hash_text(&ctx.font_family);
                let font_size_bits = ctx.font_size.to_bits();
                let font_weight = ctx.font_weight;
                self.measure_cache.retain(|k, _| {
                    k.text_hash != text_hash
                        || k.font_family_hash != font_family_hash
                        || k.font_size_bits != font_size_bits
                        || k.font_weight != font_weight
                });
            }
            self.node_to_view.remove(&node);
            self.prev_frames.remove(&view_id);
            if let Some(parent) = self.taffy.parent(node) {
                let _ = self.taffy.remove_child(parent, node);
            }
            let _ = self.taffy.remove(node);
        }
    }

    pub fn compute<F>(&mut self, root_view_id: u64, width: f32, height: f32, measure: &F)
    where
        F: Fn(&str, &str, f32, u16, f32) -> (f32, f32),
    {
        let root_node = self.view_to_node[&root_view_id];
        let cache = &mut self.measure_cache;

        self.taffy
            .compute_layout_with_measure(
                root_node,
                Size {
                    width: AvailableSpace::Definite(width),
                    height: AvailableSpace::Definite(height),
                },
                |known_dimensions, available_space, _node_id, context, _style| {
                    if let Size {
                        width: Some(w),
                        height: Some(h),
                    } = known_dimensions
                    {
                        return Size {
                            width: w,
                            height: h,
                        };
                    }

                    let Some(ctx) = context else {
                        return Size::ZERO;
                    };

                    let max_width = match available_space.width {
                        AvailableSpace::Definite(w) => w,
                        AvailableSpace::MinContent => 0.0,
                        AvailableSpace::MaxContent => f32::INFINITY,
                    };

                    let key = MeasureCacheKey {
                        text_hash: hash_text(&ctx.text),
                        font_family_hash: hash_text(&ctx.font_family),
                        font_size_bits: ctx.font_size.to_bits(),
                        font_weight: ctx.font_weight,
                        max_width_bucket: (max_width * 2.0) as u32,
                    };

                    let (w, h) = *cache
                        .entry(key)
                        .or_insert_with(|| {
                            measure(
                                &ctx.text,
                                &ctx.font_family,
                                ctx.font_size,
                                ctx.font_weight,
                                max_width,
                            )
                        });

                    Size {
                        width: known_dimensions.width.unwrap_or(w),
                        height: known_dimensions.height.unwrap_or(h),
                    }
                },
            )
            .expect("layout computation failed");
    }

    pub fn collect_changed_frames(&mut self, root_view_id: u64) -> Vec<(u64, Frame)> {
        let mut changed = Vec::new();
        if let Some(&root) = self.view_to_node.get(&root_view_id) {
            self.walk_layout(root, 0.0, 0.0, &mut changed);
        }
        changed
    }

    fn walk_layout(
        &mut self,
        node: NodeId,
        parent_x: f32,
        parent_y: f32,
        changed: &mut Vec<(u64, Frame)>,
    ) {
        let layout = *self.taffy.layout(node).unwrap();
        let abs_x = parent_x + layout.location.x;
        let abs_y = parent_y + layout.location.y;
        // Use parent-relative coordinates — NSView.frame is relative to superview
        let frame = Frame {
            x: layout.location.x,
            y: layout.location.y,
            w: layout.size.width,
            h: layout.size.height,
        };

        if let Some(&view_id) = self.node_to_view.get(&node) {
            let prev = self.prev_frames.get(&view_id).copied();
            if prev != Some(frame) {
                self.prev_frames.insert(view_id, frame);
                changed.push((view_id, frame));
            }
        }

        let children: Vec<NodeId> = self.taffy.child_ids(node).collect();
        for child in children {
            self.walk_layout(child, abs_x, abs_y, changed);
        }
    }

    pub fn content_size(&self, view_id: u64) -> Option<(f32, f32)> {
        let &node = self.view_to_node.get(&view_id)?;
        let layout = self.taffy.layout(node).ok()?;
        Some((layout.content_size.width, layout.content_size.height))
    }

    pub fn clear_measure_cache(&mut self) {
        self.measure_cache.clear();
    }
}

impl Default for LayoutEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn hash_text(text: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Style;
    use crate::val::Val;
    use std::cell::Cell;

    fn noop_measure(_: &str, _: &str, _: f32, _: u16, _: f32) -> (f32, f32) {
        (50.0, 16.0)
    }

    #[test]
    fn single_node_layout() {
        let mut engine = LayoutEngine::new();
        let s = Style::new().width(Val::Px(100.0)).height(Val::Px(50.0));
        engine.add_leaf(1, &s, None);
        engine.compute(1, 800.0, 600.0, &noop_measure);

        let changed = engine.collect_changed_frames(1);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].0, 1);
        assert_eq!(changed[0].1.w, 100.0);
        assert_eq!(changed[0].1.h, 50.0);
    }

    #[test]
    fn two_children_in_column() {
        let mut engine = LayoutEngine::new();
        let child_style = Style::new().width(Val::Px(100.0)).height(Val::Px(50.0));
        engine.add_leaf(1, &child_style, None);
        engine.add_leaf(2, &child_style, None);

        let parent_style = Style::new().width(Val::Px(100.0)).height(Val::Px(100.0));
        engine.add_container(3, &parent_style, true, &[1, 2]);

        engine.compute(3, 800.0, 600.0, &noop_measure);
        let changed = engine.collect_changed_frames(3);

        let child1 = changed.iter().find(|(id, _)| *id == 1).unwrap().1;
        let child2 = changed.iter().find(|(id, _)| *id == 2).unwrap().1;

        assert_eq!(child1.y, 0.0);
        assert_eq!(child2.y, 50.0, "Second child should be below first");
    }

    #[test]
    fn two_children_in_row() {
        let mut engine = LayoutEngine::new();
        let child_style = Style::new().width(Val::Px(100.0)).height(Val::Px(50.0));
        engine.add_leaf(1, &child_style, None);
        engine.add_leaf(2, &child_style, None);

        let parent_style = Style::new().width(Val::Px(200.0)).height(Val::Px(50.0));
        engine.add_container(3, &parent_style, false, &[1, 2]);

        engine.compute(3, 800.0, 600.0, &noop_measure);
        let changed = engine.collect_changed_frames(3);

        let child1 = changed.iter().find(|(id, _)| *id == 1).unwrap().1;
        let child2 = changed.iter().find(|(id, _)| *id == 2).unwrap().1;

        assert_eq!(child1.x, 0.0);
        assert_eq!(child2.x, 100.0, "Second child should be right of first");
    }

    #[test]
    fn flex_grow_distributes_space() {
        let mut engine = LayoutEngine::new();
        let child_style = Style::new().flex_grow(1.0).height(Val::Px(50.0));
        engine.add_leaf(1, &child_style, None);
        engine.add_leaf(2, &child_style, None);

        let parent_style = Style::new().width(Val::Px(300.0)).height(Val::Px(50.0));
        engine.add_container(3, &parent_style, false, &[1, 2]);

        engine.compute(3, 800.0, 600.0, &noop_measure);
        let changed = engine.collect_changed_frames(3);

        let child1 = changed.iter().find(|(id, _)| *id == 1).unwrap().1;
        let child2 = changed.iter().find(|(id, _)| *id == 2).unwrap().1;

        assert_eq!(child1.w, 150.0, "Each child should get half");
        assert_eq!(child2.w, 150.0);
    }

    #[test]
    fn text_measurement_called() {
        let call_count = Cell::new(0u32);
        let measure = |_: &str, _: &str, _: f32, _: u16, _: f32| -> (f32, f32) {
            call_count.set(call_count.get() + 1);
            (80.0, 16.0)
        };

        let mut engine = LayoutEngine::new();
        let s = Style::new();
        engine.add_leaf(
            1,
            &s,
            Some(TextContext {
                text: "Hello".into(),
                font_family: "system".into(),
                font_size: 14.0,
                font_weight: 400,
            }),
        );

        let parent = Style::new().width(Val::Px(200.0)).height(Val::Px(100.0));
        engine.add_container(2, &parent, true, &[1]);

        engine.compute(2, 800.0, 600.0, &measure);
        assert!(call_count.get() >= 1, "Measure should be called for text nodes");
    }

    #[test]
    fn measure_cache_hit() {
        let call_count = Cell::new(0u32);
        let measure = |_: &str, _: &str, _: f32, _: u16, _: f32| -> (f32, f32) {
            call_count.set(call_count.get() + 1);
            (80.0, 16.0)
        };

        let mut engine = LayoutEngine::new();
        let s = Style::new();
        engine.add_leaf(
            1,
            &s,
            Some(TextContext {
                text: "Hello".into(),
                font_family: "system".into(),
                font_size: 14.0,
                font_weight: 400,
            }),
        );

        let parent = Style::new().width(Val::Px(200.0)).height(Val::Px(100.0));
        engine.add_container(2, &parent, true, &[1]);

        engine.compute(2, 800.0, 600.0, &measure);
        let first_count = call_count.get();

        engine.compute(2, 800.0, 600.0, &measure);
        assert_eq!(
            call_count.get(),
            first_count,
            "Second compute should hit cache"
        );
    }

    #[test]
    fn diff_no_change_no_set_frame() {
        let mut engine = LayoutEngine::new();
        let s = Style::new().width(Val::Px(100.0)).height(Val::Px(50.0));
        engine.add_leaf(1, &s, None);
        engine.compute(1, 800.0, 600.0, &noop_measure);

        let first = engine.collect_changed_frames(1);
        assert_eq!(first.len(), 1);

        // Second compute with no changes
        engine.compute(1, 800.0, 600.0, &noop_measure);
        let second = engine.collect_changed_frames(1);
        assert_eq!(second.len(), 0, "No changes should produce no frames");
    }

    #[test]
    fn remove_node_cleans_maps() {
        let mut engine = LayoutEngine::new();
        let s = Style::new().width(Val::Px(100.0)).height(Val::Px(50.0));
        engine.add_leaf(1, &s, None);
        assert!(engine.view_to_node.contains_key(&1));

        engine.remove(1);
        assert!(!engine.view_to_node.contains_key(&1));
        assert!(!engine.prev_frames.contains_key(&1));
    }

    #[test]
    fn nested_containers_absolute_positions() {
        let mut engine = LayoutEngine::new();
        let leaf = Style::new().width(Val::Px(50.0)).height(Val::Px(20.0));
        engine.add_leaf(1, &leaf, None);

        let inner = Style::new()
            .width(Val::Px(100.0))
            .height(Val::Px(40.0))
            .padding(10.0);
        engine.add_container(2, &inner, true, &[1]);

        let outer = Style::new().width(Val::Px(200.0)).height(Val::Px(100.0));
        engine.add_container(3, &outer, true, &[2]);

        engine.compute(3, 800.0, 600.0, &noop_measure);
        let changed = engine.collect_changed_frames(3);

        let leaf_frame = changed.iter().find(|(id, _)| *id == 1).unwrap().1;
        // Leaf should be offset by inner padding (10.0)
        assert!(
            leaf_frame.x >= 10.0,
            "Leaf x should include padding, got {}",
            leaf_frame.x
        );
        assert!(
            leaf_frame.y >= 10.0,
            "Leaf y should include padding, got {}",
            leaf_frame.y
        );
    }

    #[test]
    fn padding_affects_children_position() {
        let mut engine = LayoutEngine::new();
        let child = Style::new().width(Val::Px(50.0)).height(Val::Px(20.0));
        engine.add_leaf(1, &child, None);

        let parent = Style::new()
            .width(Val::Px(200.0))
            .height(Val::Px(100.0))
            .padding(20.0);
        engine.add_container(2, &parent, true, &[1]);

        engine.compute(2, 800.0, 600.0, &noop_measure);
        let changed = engine.collect_changed_frames(2);

        let child_frame = changed.iter().find(|(id, _)| *id == 1).unwrap().1;
        assert_eq!(child_frame.x, 20.0, "Child should be offset by parent padding");
        assert_eq!(child_frame.y, 20.0);
    }

    #[test]
    fn remove_child_from_parent_then_relayout() {
        let mut engine = LayoutEngine::new();
        let child1 = Style::new().width(Val::Px(50.0)).height(Val::Px(20.0));
        let child2 = Style::new().width(Val::Px(50.0)).height(Val::Px(20.0));
        engine.add_leaf(1, &child1, None);
        engine.add_leaf(2, &child2, None);

        let parent = Style::new().width(Val::Px(200.0)).height(Val::Px(100.0));
        engine.add_container(3, &parent, true, &[1, 2]);

        engine.compute(3, 800.0, 600.0, &noop_measure);
        let _ = engine.collect_changed_frames(3);

        // Remove child 1 — must detach from parent first
        engine.remove(1);

        // Re-layout should not panic
        engine.compute(3, 800.0, 600.0, &noop_measure);
        let changed = engine.collect_changed_frames(3);

        // Only child 2 and parent remain
        assert!(changed.iter().all(|(id, _)| *id != 1), "Removed child should not appear");
    }

    #[test]
    fn update_text_missing_node_is_noop() {
        let mut engine = LayoutEngine::new();
        engine.update_text(9999, "hello".to_string());
        // Should not panic
    }

    #[test]
    fn update_text_evicts_stale_cache() {
        let call_count = Cell::new(0u32);
        let measure = |_: &str, _: &str, _: f32, _: u16, _: f32| -> (f32, f32) {
            call_count.set(call_count.get() + 1);
            (80.0, 16.0)
        };

        let mut engine = LayoutEngine::new();
        let s = Style::new();
        engine.add_leaf(
            1,
            &s,
            Some(TextContext {
                text: "old".into(),
                font_family: "system".into(),
                font_size: 14.0,
                font_weight: 400,
            }),
        );

        let parent = Style::new().width(Val::Px(200.0)).height(Val::Px(100.0));
        engine.add_container(2, &parent, true, &[1]);

        engine.compute(2, 800.0, 600.0, &measure);
        let before = call_count.get();

        engine.update_text(1, "new".to_string());
        engine.compute(2, 800.0, 600.0, &measure);
        assert!(
            call_count.get() > before,
            "Measure should be called again for new text (old cache evicted)"
        );
    }
}
