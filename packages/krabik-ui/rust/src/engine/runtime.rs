//! The UI runtime.
//!
//! The runtime owns the current tree and its frames. Every update rebuilds the
//! tree, reconciles it with the previous one, lays it out, and emits one batch
//! of operations for the platform renderer.

use std::collections::HashMap;

use crate::geometry::{Rect, Size};
use crate::layout::{self, LayoutResult};
use crate::measure::Measure;
use crate::render::{self, Op, Renderer};
use crate::style::{ColorContext, ColorScheme};
use crate::theme::Theme;
use crate::tree::{self, BuildInfo, ListExtent, ListMeasurements, NodeId, ROOT_ID, UiNode};
use crate::ui::{ListProps, RawWidget};

/// The result of rebuilding the UI: the used size and the operations to apply.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The size the root node occupies in the viewport.
    pub size: Size,
    /// The operations the renderer has to apply.
    pub ops: Vec<Op>,
}

impl Update {
    /// Whether the renderer has nothing to do.
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
}

/// The row that currently holds focus inside a recycled list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowFocus {
    /// The recycled list that owns the row.
    pub list: NodeId,
    /// The item index the focused row shows.
    pub index: usize,
    /// The field node inside the row that has focus.
    pub field: NodeId,
    /// Whether the row was torn down while the field held focus.
    ///
    /// A blur in this state is a consequence of recycling, not a user action,
    /// so the runtime keeps the focus to restore it when the row comes back.
    pub parked: bool,
}

/// Owns the UI tree and coordinates layout and reconciliation.
pub struct Runtime {
    tree: UiNode,
    layout: LayoutResult,
    measurer: Box<dyn Measure>,
    /// Scroll offsets in logical points, keyed by the scroll node id.
    scroll_offsets: HashMap<NodeId, f32>,
    /// The extent of every list in the last built tree.
    lists: HashMap<NodeId, ListExtent>,
    /// Measured heights and prefix sums for variable-height lists.
    measurements: HashMap<NodeId, ListMeasurements>,
    /// The node that currently has native focus, if any.
    focused: Option<NodeId>,
    /// For each list, the item index that holds the focused node.
    focused_rows: HashMap<NodeId, usize>,
    /// Focus inside a recycled list, kept across the row's recycling.
    row_focus: Option<RowFocus>,
    /// Item sources of recycled lists, used to build a row on demand.
    row_sources: HashMap<NodeId, ListProps>,
    /// The viewport of the last update, needed to window lists on scroll.
    viewport: Size,
    /// Incremented on every rebuild; stamped into recycled lists so their
    /// adapters rebind the visible rows after an app state change.
    revision: u64,
    /// The appearance colours are resolved for.
    scheme: ColorScheme,
    /// The colours the theme roles are resolved to.
    theme: Theme,
    /// What every text size is multiplied by; see [`Runtime::set_text_scale`].
    text_scale: f32,
    /// The height each list had in the last layout, which is what its window
    /// has to cover.
    list_heights: HashMap<NodeId, f32>,
    /// A control the user just changed, updated by the next render even when
    /// its description is unchanged.
    reapply: Option<NodeId>,
    /// The same for a control inside a recycled row, which is updated when
    /// its row is bound again.
    row_reapply: Option<NodeId>,
}

impl Runtime {
    /// Creates a runtime with the given measurement implementation.
    pub fn new(measurer: Box<dyn Measure>) -> Self {
        Self {
            tree: UiNode::empty(),
            layout: LayoutResult::default(),
            measurer,
            scroll_offsets: HashMap::new(),
            lists: HashMap::new(),
            measurements: HashMap::new(),
            focused: None,
            focused_rows: HashMap::new(),
            row_focus: None,
            row_sources: HashMap::new(),
            viewport: Size::ZERO,
            revision: 0,
            scheme: ColorScheme::Light,
            theme: Theme::DEFAULT,
            text_scale: 1.0,
            list_heights: HashMap::new(),
            reapply: None,
            row_reapply: None,
        }
    }

    /// Chooses the appearance colours are resolved for. The next update
    /// carries the colours that changed.
    pub fn set_color_scheme(&mut self, scheme: ColorScheme) {
        self.scheme = scheme;
    }

    /// Chooses the theme the named colours, such as
    /// [`Color::PRIMARY`](crate::style::Color::PRIMARY), are resolved
    /// against. The next update carries the colours that changed.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Sets the factor every text size, line height and letter spacing is
    /// multiplied by. The next update carries the texts that changed.
    ///
    /// This is for a platform whose text views do not follow the user's
    /// text size by themselves (iOS). The sizes are scaled in the tree, so
    /// layout, measurement and the renderer all see the scaled values, and a
    /// new factor reaches them as ordinary updates.
    pub fn set_text_scale(&mut self, scale: f32) {
        self.text_scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
    }

    /// Makes the next render update the control `id` from the description,
    /// whether or not the description changed.
    ///
    /// Called when the user changed the control: the native view already
    /// shows the new value, and the application may not accept it.
    pub fn reapply(&mut self, id: NodeId) {
        self.reapply = Some(id);
    }

    /// The control to update while binding `row`, if it is inside that row.
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub(crate) fn take_row_reapply(&mut self, row: &UiNode) -> Option<NodeId> {
        let id = self.row_reapply?;
        tree::find(row, id)?;
        self.row_reapply.take()
    }

    /// Rebuilds the tree from `element` and returns the batch to apply.
    pub fn update(&mut self, element: &RawWidget, viewport: Size) -> Update {
        // A viewport change relayouts every node; animating that would make a
        // rotation or split-screen resize look like a deliberate transition.
        let suppress_animation = self.viewport != viewport;
        self.viewport = viewport;

        // Most messages change little or nothing on a given host. When the
        // rebuilt tree equals the current one, the frames are still valid, so
        // the layout pass (and the native text measurement behind it) is
        // skipped. The new tree still replaces the old one: it carries the
        // handlers of this render.
        let (mut first, first_info) = self.build(element, viewport);
        tree::stamp_recycler_revision(&mut first, self.revision);
        let unchanged =
            !suppress_animation && first_info.reset_scroll.is_empty() && first == self.tree;

        // Lists whose content was replaced start again from the top.
        let mut reset: Vec<NodeId> = Vec::new();
        let (mut next, info, layout) = if unchanged {
            (first, first_info, None)
        } else {
            // Variable-height lists converge in a couple of passes: the first
            // one measures the rows it materialized, the next uses those
            // heights to recompute the prefix sums and the window. Cap the
            // loop so a row whose height oscillates with the window cannot
            // spin forever.
            let mut iteration = 0;
            let mut built = (first, first_info);
            loop {
                let (next, info) = built;
                for id in &info.reset_scroll {
                    self.scroll_offsets.remove(id);
                    if !reset.contains(id) {
                        reset.push(*id);
                    }
                }
                let layout = layout::compute(&next, viewport, self.measurer.as_ref());
                let changed =
                    self.record_heights(&info, &layout) | self.record_list_heights(&info, &layout);
                iteration += 1;
                if !changed || iteration >= 3 {
                    break (next, info, Some(layout));
                }
                built = self.build(element, viewport);
            }
        };

        // RecyclerView does not know that the application description changed;
        // a new revision is part of the node properties, so the diff emits an
        // update and the adapter rebinds its attached cells.
        self.revision = self.revision.wrapping_add(1);
        tree::stamp_recycler_revision(&mut next, self.revision);

        // A focused node that disappeared (for example a screen swap) cannot
        // be pinned anymore.
        let focus_lost = self
            .focused
            .is_some_and(|id| tree::find(&next, id).is_none());
        if focus_lost {
            self.focused = None;
            self.focused_rows.clear();
        }

        if let Some(focus) = self.row_focus {
            // A screen switch or a shorter list invalidates the logical focus.
            let present = info
                .recycled
                .get(&focus.list)
                .is_some_and(|props| focus.index < props.item_count);
            if !present {
                self.row_focus = None;
            }
        }

        self.lists = info.lists;
        self.row_sources = info.recycled;
        self.focused_rows = if focus_lost {
            HashMap::new()
        } else {
            info.focused_rows
        };

        // A control outside this tree lives in a recycled row.
        let reapply = self.reapply.take();
        let in_tree = reapply.filter(|id| tree::find(&next, *id).is_some());
        if in_tree.is_none() && reapply.is_some() {
            self.row_reapply = reapply;
        }

        let mut ops = render::diff_reapplying(&self.tree, &next, in_tree);
        if let Some(layout) = layout {
            let mut layout_ops = render::diff_layout(&self.tree, &next, &self.layout, &layout);
            if suppress_animation {
                for op in &mut layout_ops {
                    if let render::Op::Layout { animation, .. } = op {
                        *animation = None;
                    }
                }
            }
            ops.extend(layout_ops);
            self.layout = layout;
        }
        // The engine forgot these offsets; the native scroll views are told
        // last, once their content has its new size.
        for id in reset {
            if tree::find(&next, id).is_some_and(UiNode::is_renderable) {
                ops.push(render::Op::ScrollTo { id, offset: 0.0 });
            }
        }

        let size = self
            .layout
            .frames
            .get(&ROOT_ID)
            .map_or(viewport, |root| Size::new(root.width, root.height));

        self.tree = next;

        Update { size, ops }
    }

    /// Builds the tree for `element` with the current scroll and focus state.
    fn build(&mut self, element: &RawWidget, viewport: Size) -> (UiNode, BuildInfo) {
        let (mut tree, info) = tree::build_with_focus(
            element,
            &self.scroll_offsets,
            viewport,
            &mut self.measurements,
            &self.focused_rows,
            self.focused,
            &self.list_heights,
        );
        tree::resolve_colors(&mut tree, &ColorContext::new(self.scheme, &self.theme));
        tree::resolve_text(&mut tree, &self.theme.typography);
        tree::scale_text(&mut tree, self.text_scale);
        (tree, info)
    }

    /// Stores the heights the last layout produced for variable-height rows.
    ///
    /// Returns whether anything changed, which asks for another build so the
    /// prefix sums and the materialized window follow the new measurements.
    /// Remembers how tall each list was laid out. Returns whether a list is
    /// taller than the window it was built for, which leaves rows missing
    /// at its end until it is built again.
    fn record_list_heights(&mut self, info: &BuildInfo, layout: &LayoutResult) -> bool {
        let mut grew = false;
        self.list_heights
            .retain(|id, _| info.lists.contains_key(id));
        for id in info.lists.keys() {
            let Some(frame) = layout.frames.get(id) else {
                continue;
            };
            let height = frame.height.max(0.0);
            if let Some(used) = info.window_heights.get(id)
                && height > used + 0.5
            {
                grew = true;
            }
            self.list_heights.insert(*id, height);
        }
        grew
    }

    /// The height the window of list `id` has to cover.
    fn list_height(&self, id: NodeId) -> f32 {
        match self.list_heights.get(&id) {
            Some(height) if *height > 0.5 => height.min(self.viewport.height),
            _ => self.viewport.height,
        }
    }

    fn record_heights(&mut self, info: &BuildInfo, layout: &LayoutResult) -> bool {
        let mut changed = false;

        for (list_id, rows) in &info.rows {
            let Some(measurement) = self.measurements.get_mut(list_id) else {
                continue;
            };

            for (row_id, key_hash, index) in rows {
                let Some(frame) = layout.frames.get(row_id) else {
                    continue;
                };
                let height = frame.height.max(0.0);
                let previous = measurement
                    .heights
                    .get(key_hash)
                    .copied()
                    .unwrap_or(measurement.estimate);
                if (previous - height).abs() > 0.5 {
                    measurement.heights.insert(*key_hash, height);
                    // Patch the cached prefix in place: every following item
                    // shifts by the height delta. A full rebuild would be
                    // O(n) per measured row.
                    let start = index.saturating_add(1);
                    if let Some(suffix) = measurement.prefix.get_mut(start..) {
                        let delta = height - previous;
                        for value in suffix {
                            *value += delta;
                        }
                    }
                    changed = true;
                }
            }
        }

        changed
    }

    /// Records the focus of a native input.
    ///
    /// The runtime keeps the row that holds the focused node materialized, so
    /// scrolling does not tear the field down and lose its focus and text.
    /// Returns whether the focused node changed.
    pub fn set_focus(&mut self, id: NodeId, focused: bool) -> bool {
        if focused {
            if self.focused == Some(id) {
                return false;
            }
            self.focused = Some(id);
            self.focused_rows.clear();
            // A main-tree input takes focus away from a recycled row.
            self.row_focus = None;
            true
        } else if self.focused == Some(id) {
            self.focused = None;
            self.focused_rows.clear();
            true
        } else {
            false
        }
    }

    /// Records focus of a field inside a recycled row.
    ///
    /// Recycled rows are not part of the main tree, so their focus is tracked
    /// separately and survives the row being recycled. A blur while the row is
    /// parked is not treated as a user action.
    pub fn set_row_focus(
        &mut self,
        list: NodeId,
        index: usize,
        field: NodeId,
        focused: bool,
    ) -> bool {
        if focused {
            let next = RowFocus {
                list,
                index,
                field,
                parked: false,
            };
            let changed = self.row_focus != Some(next);
            self.row_focus = Some(next);
            self.focused = None;
            self.focused_rows.clear();
            changed
        } else if self.row_focus.is_some_and(|focus| focus.field == field) {
            if self.row_focus.is_some_and(|focus| focus.parked) {
                false
            } else {
                self.row_focus = None;
                true
            }
        } else {
            false
        }
    }

    /// Marks the focused row as torn down before its field loses focus.
    pub fn park_row_focus(&mut self, field: NodeId) -> bool {
        if let Some(focus) = &mut self.row_focus
            && focus.field == field
            && !focus.parked
        {
            focus.parked = true;
            return true;
        }
        false
    }

    /// The row focus, for a renderer that is about to rebind a row.
    pub fn row_focus(&self) -> Option<RowFocus> {
        self.row_focus
    }

    /// Records the scroll offset of a list and reports whether its window
    /// changed and the UI has to be rebuilt.
    ///
    /// Sub-pixel and sub-row scrolls only update the stored offset: the
    /// materialized rows stay valid until the visible range actually moves.
    pub fn scroll(&mut self, id: NodeId, offset: f32) -> bool {
        // A list scrolls within its own height, not the host's.
        let viewport_height = self.list_height(id);
        let Some(extent) = self.lists.get(&id).copied() else {
            return false;
        };

        let Some(height) = extent.item_height else {
            let Some(measurement) = self.measurements.get_mut(&id) else {
                return false;
            };
            let total = measurement.prefix.last().copied().unwrap_or(0.0);
            let offset = offset.clamp(0.0, (total - viewport_height).max(0.0));
            let previous = self.scroll_offsets.insert(id, offset).unwrap_or(0.0);
            if (previous - offset).abs() < f32::EPSILON {
                return false;
            }

            let pin = self.focused_rows.get(&id).copied();
            let before = measurement.window;
            let after = tree::variable_window(
                &measurement.prefix,
                viewport_height,
                offset,
                extent.buffer,
                pin,
            );
            return before != after;
        };

        let offset = offset.clamp(
            0.0,
            (extent.count as f32 * height - viewport_height).max(0.0),
        );
        let previous = self.scroll_offsets.insert(id, offset).unwrap_or(0.0);
        if (previous - offset).abs() < f32::EPSILON {
            return false;
        }

        let pin = self.focused_rows.get(&id).copied();
        let before = tree::fixed_window(extent, viewport_height, previous, pin);
        let after = tree::fixed_window(extent, viewport_height, offset, pin);
        before != after
    }

    /// The item source of a recycled list, for building rows on demand.
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub(crate) fn row_source(&self, id: NodeId) -> Option<&ListProps> {
        self.row_sources.get(&id)
    }

    /// The number of items a recycled list currently reports.
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub(crate) fn recycled_item_count(&self, id: NodeId) -> Option<usize> {
        self.row_sources.get(&id).map(|props| props.item_count)
    }

    /// Builds one recycled row with its own root id.
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub(crate) fn build_subtree(&self, element: &RawWidget, root: NodeId) -> UiNode {
        let mut tree = tree::build_at(element, root).0;
        tree::resolve_colors(&mut tree, &ColorContext::new(self.scheme, &self.theme));
        tree::resolve_text(&mut tree, &self.theme.typography);
        tree::scale_text(&mut tree, self.text_scale);
        tree
    }

    /// Lays out a row built by [`Runtime::build_subtree`].
    #[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
    pub(crate) fn layout_tree(&self, tree: &UiNode, viewport: Size) -> LayoutResult {
        layout::compute(tree, viewport, self.measurer.as_ref())
    }

    /// The scroll offset recorded for a node, if any.
    pub fn scroll_offset(&self, id: NodeId) -> f32 {
        self.scroll_offsets.get(&id).copied().unwrap_or(0.0)
    }

    /// Rebuilds the tree and applies the resulting batch in one call.
    pub fn render(
        &mut self,
        element: &RawWidget,
        viewport: Size,
        renderer: &mut dyn Renderer,
    ) -> Size {
        let update = self.update(element, viewport);
        renderer.apply(&update.ops);
        update.size
    }

    /// The current tree.
    pub fn tree(&self) -> &UiNode {
        &self.tree
    }

    /// The frames of the last layout pass.
    pub fn frames(&self) -> &HashMap<NodeId, Rect> {
        &self.layout.frames
    }

    /// The height the content needs, regardless of the viewport's height:
    /// the bottom edge of the lowest top-level node.
    ///
    /// The synthetic root always fills the viewport, so a host that should
    /// wrap its content, such as a bottom sheet, asks for this instead.
    pub fn content_height(&self) -> f32 {
        self.tree
            .children
            .iter()
            .filter_map(|child| self.layout.frames.get(&child.id))
            .map(|frame| frame.y + frame.height)
            .fold(0.0, f32::max)
    }

    /// The scrollable content sizes of the last layout pass.
    pub fn content_sizes(&self) -> &HashMap<NodeId, Size> {
        &self.layout.content_sizes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Constraints;
    use crate::host::Actions;
    use crate::measure::ApproximateMeasure;
    use crate::render::RecordingRenderer;
    use crate::tree::NodeKind;
    use crate::ui::Widget;
    use crate::widgets::LeafWidget;
    use std::sync::Arc;

    use crate::ui::{
        Button, Column, Container, Length, List, ScrollView, Switch, Text, TextField, TextProps,
    };

    /// What the widget `id` asks to be told about.
    fn actions(runtime: &Runtime, id: NodeId) -> Actions {
        tree::find(runtime.tree(), id)
            .and_then(Actions::of)
            .unwrap_or_default()
    }

    fn viewport() -> Size {
        Size::new(300.0, 600.0)
    }

    fn screen(content: &str) -> Widget {
        Column::new()
            .child(Text::new(content))
            .child(Button::new("Click").on_click(()))
            .into()
    }

    /// Layout operations are applied after every other operation of a batch.
    fn assert_layout_suffix(ops: &[Op]) {
        if let Some(first) = ops.iter().position(|op| matches!(op, Op::Layout { .. })) {
            assert!(
                ops[first..]
                    .iter()
                    .all(|op| matches!(op, Op::Layout { .. })),
                "layout operations must come last: {ops:?}"
            );
        }
    }

    #[test]
    fn content_height_ignores_the_viewport_height() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let element: Widget = Column::new()
            .padding(10)
            .child(Text::new("one"))
            .child(Text::new("two"))
            .into();
        runtime.update(&element, Size::new(320.0, 900.0));
        let height = runtime.content_height();
        assert!(height > 0.0 && height < 900.0, "content height {height}");
    }

    #[test]
    fn layout_operations_come_last_in_every_batch() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));

        let update = runtime.update(&screen("Hello"), viewport());
        assert!(
            update.ops.iter().any(|op| matches!(op, Op::Create(_))),
            "{:?}",
            update.ops
        );
        assert_layout_suffix(&update.ops);

        // An update and a layout change in the same frame.
        let update = runtime.update(&screen("Hello, Rust!"), Size::new(200.0, 500.0));
        assert!(
            update.ops.iter().any(|op| matches!(op, Op::Update(_))),
            "{:?}",
            update.ops
        );
        assert_layout_suffix(&update.ops);

        // Viewport-only changes emit layouts and nothing else.
        let update = runtime.update(&screen("Hello, Rust!"), Size::new(180.0, 400.0));
        assert!(!update.ops.is_empty(), "{:?}", update.ops);
        assert!(
            update.ops.iter().all(|op| matches!(op, Op::Layout { .. })),
            "{:?}",
            update.ops
        );
    }

    #[test]
    fn the_first_update_creates_every_native_node() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let update = runtime.update(&screen("Hello"), viewport());

        let creates = update
            .ops
            .iter()
            .filter(|op| matches!(op, Op::Create(_)))
            .count();
        assert_eq!(creates, 2);
        assert_eq!(
            update
                .ops
                .iter()
                .filter(|op| matches!(op, Op::Layout { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn rebuilding_an_unchanged_screen_emits_nothing() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&screen("Hello"), viewport());
        let update = runtime.update(&screen("Hello"), viewport());

        assert!(update.is_empty(), "{:?}", update.ops);
    }

    #[test]
    fn changing_text_emits_a_single_update() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&screen("Hello"), viewport());
        let update = runtime.update(&screen("Hello, Rust!"), viewport());

        assert_eq!(update.ops.len(), 1, "{:?}", update.ops);
        assert!(matches!(&update.ops[0], Op::Update(_)));
    }

    #[test]
    fn buttons_report_clicks() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&screen("Hello"), viewport());

        let button = runtime.tree().children[0]
            .children
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Leaf(LeafWidget::Button(_))))
            .unwrap();

        assert!(actions(&runtime, button.id).click.is_set());
        assert_eq!(actions(&runtime, ROOT_ID), Actions::default());
    }

    #[test]
    fn containers_report_taps() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let element: Widget = Column::new()
            .child(
                Container::new()
                    .on_tap(())
                    .child(Text::new("Open"))
                    .child(Button::new("Delete").on_click(())),
            )
            .child(Container::new().child(Text::new("Plain")))
            .into();
        let update = runtime.update(&element, viewport());

        let column = &runtime.tree().children[0];
        let (tappable, plain) = (&column.children[0], &column.children[1]);
        assert!(actions(&runtime, tappable.id).click.is_set());
        // The button inside keeps a handler of its own.
        assert!(actions(&runtime, tappable.children[1].id).click.is_set());
        assert_eq!(actions(&runtime, plain.id), Actions::default());

        // A container has a native view even when it paints nothing: the
        // view is what receives the tap.
        let created = |id| {
            update
                .ops
                .iter()
                .any(|op| matches!(op, Op::Create(node) if node.id == id))
        };
        assert!(created(tappable.id));
        assert!(created(plain.id));
        assert!(!created(column.id));
    }

    #[test]
    fn scroll_containers_and_lists_report_a_pull_to_refresh() {
        let screen = |refreshable: bool, refreshing: bool| -> Widget {
            let mut scroll = ScrollView::new().height(200).child(Text::new("Content"));
            let mut list = List::new(Arc::new(vec![0usize, 1, 2]))
                .item_height(40)
                .key(|index| index.to_string())
                .row(|index| Text::new(index.to_string()).into());
            if refreshable {
                scroll = scroll.on_refresh(()).refreshing(refreshing);
                list = list.on_refresh(()).refreshing(refreshing);
            }
            Column::new()
                .child(scroll)
                .child(list)
                // A horizontal container has nothing to pull down.
                .child(ScrollView::horizontal().on_refresh(()))
                .into()
        };
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&screen(true, false), viewport());
        let ids: Vec<NodeId> = runtime.tree().children[0]
            .children
            .iter()
            .map(|node| node.id)
            .collect();
        assert!(actions(&runtime, ids[0]).refresh.is_set());
        assert!(actions(&runtime, ids[1]).refresh.is_set());
        assert!(!actions(&runtime, ids[2]).refresh.is_set());

        // The indicator is a property like any other.
        let updated = |update: &Update, id| {
            update
                .ops
                .iter()
                .any(|op| matches!(op, Op::Update(node) if node.id == id))
        };
        let update = runtime.update(&screen(true, true), viewport());
        assert!(updated(&update, ids[0]) && updated(&update, ids[1]));

        // After a pull the platform's indicator is spinning whatever the
        // description says, so the same description is applied again.
        runtime.reapply(ids[0]);
        let update = runtime.update(&screen(true, true), viewport());
        assert!(updated(&update, ids[0]) && !updated(&update, ids[1]));

        // A refreshable container is another native view: it is recreated.
        runtime.update(&screen(false, false), viewport());
        let plain = runtime.tree().children[0].children[0].id;
        assert_ne!(plain, ids[0]);
    }

    #[test]
    fn text_fields_report_changes_only() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let element: Widget = Column::new()
            .child(TextField::new("").placeholder("Name").on_change(|_| ()))
            .into();
        runtime.update(&element, viewport());

        let field = runtime.tree().children[0].children[0].id;
        assert!(actions(&runtime, field).text.is_set());
        assert!(!actions(&runtime, field).click.is_set());
    }

    #[test]
    fn switches_report_toggles() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let element: Widget = Column::new()
            .child(Switch::new(false).on_toggle(|_| ()))
            .into();
        runtime.update(&element, viewport());

        let switch = runtime.tree().children[0].children[0].id;
        assert!(actions(&runtime, switch).toggle.is_set());
    }

    #[test]
    fn a_container_reports_taps_and_long_presses_apart() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let element: Widget<&'static str> = Column::new()
            .child(Container::new().on_tap("open").on_long_press("menu"))
            .child(Container::new().on_long_press("only"))
            .into();
        runtime.update(&element, viewport());

        let both = actions(&runtime, runtime.tree().children[0].children[0].id);
        let message = |actions: &Actions, event| {
            actions
                .message(&event)
                .and_then(|message| message.downcast::<&'static str>().ok())
                .map(|message| *message)
        };
        assert_eq!(message(&both, crate::host::NodeEvent::Click), Some("open"));
        assert_eq!(
            message(&both, crate::host::NodeEvent::LongPress),
            Some("menu")
        );
        let held = actions(&runtime, runtime.tree().children[0].children[1].id);
        assert_eq!(message(&held, crate::host::NodeEvent::Click), None);
        assert_eq!(
            message(&held, crate::host::NodeEvent::LongPress),
            Some("only")
        );
    }

    #[test]
    fn a_container_reports_double_taps_drags_and_pinches() {
        use crate::ui::{Axis, Drag, GesturePhase, Pinch, WidgetKind};
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {
            Twice,
            Dragged(Drag),
            Pinched(Pinch),
        }
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let element: Widget<Msg> = Column::new()
            .child(
                Container::new()
                    .on_double_tap(Msg::Twice)
                    .on_drag(Msg::Dragged)
                    .drag_axis(Axis::Horizontal)
                    .on_pinch(Msg::Pinched),
            )
            .child(Container::new().on_tap(Msg::Twice))
            .into();
        runtime.update(&element, viewport());

        let message = |actions: &Actions, event| {
            actions
                .message(&event)
                .and_then(|message| message.downcast::<Msg>().ok())
                .map(|message| *message)
        };
        let gestures = actions(&runtime, runtime.tree().children[0].children[0].id);
        assert_eq!(
            message(&gestures, crate::host::NodeEvent::DoubleTap),
            Some(Msg::Twice)
        );
        let drag = Drag {
            phase: GesturePhase::End,
            dx: 40.0,
            dy: -2.0,
            velocity_x: 900.0,
            velocity_y: 0.0,
        };
        assert_eq!(
            message(&gestures, crate::host::NodeEvent::Drag(drag)),
            Some(Msg::Dragged(drag))
        );
        let pinch = Pinch {
            phase: GesturePhase::Update,
            scale: 1.5,
            rotation: 0.25,
        };
        assert_eq!(
            message(&gestures, crate::host::NodeEvent::Pinch(pinch)),
            Some(Msg::Pinched(pinch))
        );
        let WidgetKind::Container(props) = &element.children()[0].kind else {
            panic!("expected a container");
        };
        assert_eq!(props.drag_axis, Some(Axis::Horizontal));

        // A container that only takes taps reports none of them.
        let tap_only = actions(&runtime, runtime.tree().children[0].children[1].id);
        assert_eq!(message(&tap_only, crate::host::NodeEvent::DoubleTap), None);
        assert_eq!(message(&tap_only, crate::host::NodeEvent::Drag(drag)), None);
    }

    #[test]
    fn a_handler_returns_the_message_it_was_given() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        // The message is an ordinary value; here a string built at runtime.
        let element: Widget<String> = Column::new()
            .child(Button::new("Delete").on_click(format!("note:delete:{}", 2)))
            .into();
        runtime.update(&element, viewport());

        let button = runtime.tree().children[0].children[0].id;
        let message = actions(&runtime, button)
            .click
            .message(())
            .expect("the button reports clicks");
        assert_eq!(
            message.downcast_ref::<String>().map(String::as_str),
            Some("note:delete:2")
        );
    }

    #[test]
    fn render_applies_one_batch() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        let mut renderer = RecordingRenderer::default();

        runtime.render(&screen("Hello"), viewport(), &mut renderer);
        runtime.render(&screen("Hello"), viewport(), &mut renderer);

        assert_eq!(renderer.batches.len(), 2);
        assert!(!renderer.batches[0].is_empty());
        assert!(renderer.batches[1].is_empty());
    }

    #[test]
    fn a_narrower_viewport_moves_existing_widgets() {
        struct TwoLines;

        impl Measure for TwoLines {
            fn measure(&self, text: &TextProps, constraints: Constraints) -> Size {
                let width = constraints.max_width.unwrap_or(200.0);
                let lines = if text.content.len() > 10 { 2.0 } else { 1.0 };
                Size::new(width, 20.0 * lines)
            }
        }

        let element: Widget = Column::new()
            .width_percent(1.0)
            .child(Text::new("a long text"))
            .into();

        let mut runtime = Runtime::new(Box::new(TwoLines));
        runtime.update(&element, Size::new(300.0, 600.0));
        let update = runtime.update(&element, Size::new(100.0, 600.0));

        assert!(
            update.ops.iter().any(|op| matches!(op, Op::Layout { .. })),
            "{:?}",
            update.ops
        );
        assert!(
            !update
                .ops
                .iter()
                .any(|op| matches!(op, Op::Create(_) | Op::Update(_))),
            "{:?}",
            update.ops
        );
    }

    fn list_element(count: usize) -> Widget {
        List::new(Arc::new(
            (0..count)
                .map(|index| format!("Row {index}"))
                .collect::<Vec<_>>(),
        ))
        .item_height(50.0)
        .buffer(2)
        .key(|item| item.clone())
        .row(|item| Text::new(item.clone()).into())
        .into()
    }

    #[test]
    fn scrolling_within_a_row_does_not_rebuild() {
        let element = list_element(100);
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(300.0, 200.0));
        let list_id = runtime.tree().children[0].id;

        // The first row is 50 points tall, so 10 points stay in the same window.
        assert!(!runtime.scroll(list_id, 10.0));
        assert_eq!(runtime.scroll_offset(list_id), 10.0);
    }

    #[test]
    fn scrolling_past_a_row_asks_for_a_rebuild() {
        let element = list_element(100);
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(300.0, 200.0));
        let list_id = runtime.tree().children[0].id;

        assert!(runtime.scroll(list_id, 60.0));
    }

    #[test]
    fn scrolling_is_clamped_to_the_content() {
        let element = list_element(10);
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(300.0, 200.0));
        let list_id = runtime.tree().children[0].id;

        // 10 rows of 50 points in a 200-point viewport: 300 points of travel.
        runtime.scroll(list_id, 10_000.0);
        assert_eq!(runtime.scroll_offset(list_id), 300.0);
    }

    #[test]
    fn a_rebuild_uses_the_recorded_scroll_offset() {
        let element = list_element(100);
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(300.0, 200.0));
        let list_id = runtime.tree().children[0].id;

        assert!(runtime.scroll(list_id, 350.0));
        runtime.update(&element, Size::new(300.0, 200.0));

        let scrolled = &runtime.tree().children[0].children[0].children;
        // A leading spacer marks the five rows that scrolled above the window
        // (row 7 is the first visible one, with a buffer of two).
        assert!(matches!(scrolled[0].kind, NodeKind::Spacer));
        assert_eq!(scrolled[0].style.height, Length::Points(5.0 * 50.0));
        assert_eq!(
            scrolled.last().unwrap().style.height,
            Length::Points((100.0 - 13.0) * 50.0)
        );
    }

    #[test]
    fn a_list_is_windowed_for_its_own_height() {
        /// Some lines of text above a list that takes the rest.
        fn screen(lines: usize) -> Widget {
            let items = Arc::new((0..500).collect::<Vec<usize>>());
            let mut column = Column::new().height_percent(1.0);
            for line in 0..lines {
                column = column.child(Button::new(format!("header {line}")));
            }
            column
                .child(
                    List::new(items)
                        .item_height(20.0)
                        .buffer(0)
                        .key(|index| index.to_string())
                        .row(|index| Text::new(index.to_string()).into()),
                )
                .into()
        }
        /// How many rows the list has materialized, and how tall it is.
        fn list(runtime: &Runtime) -> (usize, f32) {
            let rows = tree::preorder(runtime.tree())
                .into_iter()
                .filter(|node| matches!(&node.kind, NodeKind::Leaf(LeafWidget::Text(_))))
                .count();
            let id = *runtime.lists.keys().next().expect("the screen has a list");
            (rows, runtime.frames()[&id].height)
        }

        let viewport = Size::new(200.0, 400.0);
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));

        // Nothing is known about the list yet, so the first build covers the
        // whole viewport although the list is shorter.
        runtime.update(&screen(6), viewport);
        let (rows, height) = list(&runtime);
        assert_eq!(rows, 20);
        assert!(height < 300.0, "the headers take room: {height}");

        // From then on the window is the list's own height.
        runtime.update(&screen(6), viewport);
        let (rows, height) = list(&runtime);
        assert!(rows < 20);
        assert!(rows as f32 * 20.0 >= height);

        // Headers go away and the list grows: the same update builds the
        // rows the taller list needs, without waiting for another render.
        runtime.update(&screen(1), viewport);
        let (more, taller) = list(&runtime);
        assert!(taller > height);
        assert!(more > rows);
        assert!(more as f32 * 20.0 >= taller);
    }

    #[test]
    fn a_replaced_list_tells_the_native_view_to_start_again() {
        fn list(revision: u64) -> Widget {
            List::new(Arc::new(
                (0..200)
                    .map(|index| format!("row {index}"))
                    .collect::<Vec<_>>(),
            ))
            .revision(revision)
            .key(|item| item.clone())
            .row(|item| Text::new(item.clone()).into())
            .into()
        }

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&list(1), Size::new(120.0, 200.0));
        let id = runtime.tree().children[0].id;
        runtime.scroll(id, 600.0);
        assert_eq!(runtime.scroll_offset(id), 600.0);

        // Same content: the offset stays and nothing is said about it.
        let update = runtime.update(&list(1), Size::new(120.0, 200.0));
        assert!(
            !update
                .ops
                .iter()
                .any(|op| matches!(op, Op::ScrollTo { .. }))
        );

        // Other content under the same list: the engine forgets the offset,
        // and so must the native scroll view.
        let update = runtime.update(&list(2), Size::new(120.0, 200.0));
        assert_eq!(runtime.scroll_offset(id), 0.0);
        assert_eq!(update.ops.last(), Some(&Op::ScrollTo { id, offset: 0.0 }));
    }

    #[test]
    fn variable_rows_are_measured_and_scrollable() {
        let element: Widget = List::new(Arc::new(
            (0..200)
                // The number makes every item, and so every key, different.
                .map(|index| format!("{}{index}", "word ".repeat(1 + index % 5)))
                .collect::<Vec<_>>(),
        ))
        .buffer(2)
        .key(|item| item.clone())
        .row(|item| Text::new(item.clone()).into())
        .into();

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(120.0, 200.0));
        let list_id = runtime.tree().children[0].id;

        let measurement = &runtime.measurements[&list_id];
        assert_eq!(measurement.prefix.len(), 201);
        assert!(measurement.heights.len() >= 4);
        let mut distinct: Vec<i32> = measurement
            .heights
            .values()
            .map(|height| (height * 10.0).round() as i32)
            .collect();
        distinct.sort_unstable();
        distinct.dedup();
        assert!(distinct.len() > 1, "rows should have different heights");

        // Repeating an offset changes nothing.
        assert!(!runtime.scroll(list_id, 0.0));
        // Far enough to move the materialized range.
        assert!(runtime.scroll(list_id, 600.0));

        runtime.update(&element, Size::new(120.0, 200.0));
        let scrolled = &runtime.tree().children[0].children[0].children;
        assert!(matches!(scrolled[0].kind, NodeKind::Spacer));
    }

    #[test]
    fn a_focused_row_stays_materialized_while_scrolling() {
        let element: Widget = List::new(Arc::new(
            (0..100)
                .map(|index| format!("Row {index}"))
                .collect::<Vec<_>>(),
        ))
        .item_height(50.0)
        .buffer(3)
        .key(|item| item.clone())
        .row(|item| Text::new(item.clone()).into())
        .into();

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(300.0, 200.0));
        let list_id = runtime.tree().children[0].id;
        let row = &runtime.tree().children[0].children[0].children[2];
        let focused = row.children[0].id;

        assert!(runtime.set_focus(focused, true));
        runtime.update(&element, Size::new(300.0, 200.0));
        assert_eq!(runtime.focused_rows[&list_id], 2);

        // Far past the focused row: the window still has to include it.
        assert!(runtime.scroll(list_id, 900.0));
        runtime.update(&element, Size::new(300.0, 200.0));
        assert!(tree::find(runtime.tree(), focused).is_some());
        assert_eq!(runtime.focused_rows[&list_id], 2);

        // Releasing focus lets the row leave the window again.
        assert!(runtime.set_focus(focused, false));
        runtime.update(&element, Size::new(300.0, 200.0));
        assert!(runtime.focused_rows.is_empty());
        assert!(tree::find(runtime.tree(), focused).is_none());
    }

    #[test]
    fn row_focus_survives_recycling_until_the_user_blurs() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&screen("Hello"), viewport());

        let list = NodeId(7);
        let field = NodeId(70);
        assert!(runtime.set_row_focus(list, 3, field, true));
        assert_eq!(runtime.row_focus().unwrap().index, 3);

        // A blur that follows the row being torn down is ignored.
        assert!(runtime.park_row_focus(field));
        assert!(!runtime.set_row_focus(list, 3, field, false));
        assert!(runtime.row_focus().is_some());

        // A real blur while the row is mounted clears the logical focus.
        assert!(runtime.set_row_focus(list, 3, field, true));
        assert!(runtime.set_row_focus(list, 3, field, false));
        assert!(runtime.row_focus().is_none());

        // A main-tree input takes over the focus.
        runtime.set_row_focus(list, 3, field, true);
        runtime.set_focus(NodeId(1), true);
        assert!(runtime.row_focus().is_none());
    }

    #[test]
    fn a_viewport_change_suppresses_layout_animations() {
        let element: Widget = Text::new("animated")
            .height_percent(0.5)
            .animate(300)
            .into();

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(200.0, 500.0));
        let update = runtime.update(&element, Size::new(200.0, 400.0));

        let animations: Vec<_> = update
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Layout { animation, .. } => Some(animation.clone()),
                _ => None,
            })
            .collect();
        assert!(!animations.is_empty(), "{:?}", update.ops);
        assert!(animations.iter().all(Option::is_none), "{animations:?}");
    }

    #[test]
    fn a_different_list_on_the_same_node_resets_the_scroll() {
        let element = |prefix: &str| -> Widget {
            List::new(Arc::new(
                (0..100)
                    .map(|index| format!("{prefix}{index}"))
                    .collect::<Vec<_>>(),
            ))
            .buffer(2)
            .key(|item| item.clone())
            .row(|item| Text::new(item.clone()).into())
            .into()
        };

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element("A"), Size::new(200.0, 200.0));
        let id = runtime.tree().children[0].id;

        assert!(runtime.scroll(id, 500.0));
        runtime.update(&element("A"), Size::new(200.0, 200.0));
        assert!(runtime.scroll_offset(id) > 0.0);

        // Same position, so the same node id, but a different list: the
        // previous scroll position and heights must not leak into it.
        runtime.update(&element("B"), Size::new(200.0, 200.0));
        assert_eq!(runtime.scroll_offset(id), 0.0);
        assert_eq!(runtime.measurements[&id].window.0, 0);
    }

    #[test]
    fn scrolling_an_unknown_node_is_ignored() {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&screen("Hello"), viewport());

        assert!(!runtime.scroll(NodeId(999), 100.0));
    }

    #[test]
    fn a_measured_height_patches_the_cached_prefix() {
        let count = 100;
        let element: Widget = List::new(Arc::new((0..count).collect::<Vec<usize>>()))
            .revision(1)
            .buffer(0)
            .key(|index| format!("Row {index}"))
            .row(|index| Text::new(format!("Row {index}")).into())
            .into();

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&element, Size::new(300.0, 2_000.0));
        let id = runtime.tree().children[0].id;

        let index = 5;
        let key_hash = tree::hash_string(&format!("Row {index}"));
        let measurement = &runtime.measurements[&id];
        let previous = measurement
            .heights
            .get(&key_hash)
            .copied()
            .unwrap_or(measurement.estimate);
        let before = measurement.prefix.clone();

        let row_id = NodeId(999_999);
        let info = BuildInfo {
            rows: HashMap::from([(id, vec![(row_id, key_hash, index)])]),
            ..BuildInfo::default()
        };
        let mut layout = LayoutResult::default();
        layout.frames.insert(
            row_id,
            crate::geometry::Rect::new(0.0, 0.0, 300.0, previous + 10.0),
        );

        assert!(runtime.record_heights(&info, &layout));

        let measurement = &runtime.measurements[&id];
        assert_eq!(measurement.heights[&key_hash], previous + 10.0);
        assert_eq!(measurement.prefix[index], before[index]);
        for (item, previous) in before.iter().enumerate().take(count + 1).skip(index + 1) {
            assert_eq!(measurement.prefix[item], previous + 10.0);
        }
    }

    /// Counts text measurements, which stand for the cost of a layout pass.
    struct CountingMeasure(Arc<std::sync::atomic::AtomicUsize>);

    impl Measure for CountingMeasure {
        fn measure(&self, text: &TextProps, constraints: Constraints) -> Size {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            ApproximateMeasure.measure(text, constraints)
        }
    }

    #[test]
    fn an_unchanged_render_skips_layout_and_emits_nothing() {
        let measured = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut runtime = Runtime::new(Box::new(CountingMeasure(measured.clone())));
        assert!(
            !runtime
                .update(&screen("Hello").into_raw(), viewport())
                .is_empty()
        );
        let frames = runtime.frames().clone();
        let after_first = measured.load(std::sync::atomic::Ordering::Relaxed);
        assert!(after_first > 0);

        let update = runtime.update(&screen("Hello").into_raw(), viewport());

        assert!(update.is_empty(), "{:?}", update.ops);
        assert_eq!(update.size, viewport());
        assert_eq!(runtime.frames(), &frames);
        assert_eq!(
            measured.load(std::sync::atomic::Ordering::Relaxed),
            after_first
        );

        // A real change still lays out, and so does a new viewport.
        assert!(
            !runtime
                .update(&screen("Hello, world").into_raw(), viewport())
                .is_empty()
        );
        let before_resize = measured.load(std::sync::atomic::Ordering::Relaxed);
        assert!(before_resize > after_first);
        runtime.update(&screen("Hello, world").into_raw(), Size::new(200.0, 600.0));
        assert!(measured.load(std::sync::atomic::Ordering::Relaxed) > before_resize);
    }

    #[test]
    fn an_unchanged_render_still_takes_over_the_new_handlers() {
        fn counter(step: i32) -> Widget<i32> {
            Column::new()
                .child(Button::new("Add").on_click(step))
                .into()
        }
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&counter(1).into_raw(), viewport());
        let button = runtime.tree().children[0].children[0].id;

        let update = runtime.update(&counter(5).into_raw(), viewport());

        assert!(update.is_empty());
        let message = actions(&runtime, button)
            .click
            .message(())
            .expect("handler");
        assert_eq!(message.downcast_ref::<i32>(), Some(&5));
    }

    #[test]
    fn a_new_text_scale_updates_the_texts_and_lays_them_out_again() {
        fn page() -> Widget {
            Column::new()
                .align_items(crate::style::Align::Start)
                .child(Text::new("Hello").line_height(20).letter_spacing(1))
                .child(Text::rich([crate::ui::Span::new("big").size(30)]))
                .into()
        }
        let text = |runtime: &Runtime, index: usize| match &runtime.tree().children[0].children
            [index]
            .kind
        {
            NodeKind::Leaf(LeafWidget::Text(props)) => props.clone(),
            other => panic!("expected text, got {other:?}"),
        };
        let height = |runtime: &Runtime| {
            let id = runtime.tree().children[0].children[0].id;
            runtime.frames().get(&id).expect("laid out").height
        };

        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&page().into_raw(), viewport());
        assert_eq!(text(&runtime, 0).size, 16.0);
        assert_eq!(height(&runtime), 20.0);

        runtime.set_text_scale(1.5);
        let update = runtime.update(&page().into_raw(), viewport());

        let first = text(&runtime, 0);
        assert_eq!(first.size, 24.0);
        assert_eq!(first.line_height, Some(30.0));
        assert_eq!(first.letter_spacing, 1.5);
        assert_eq!(text(&runtime, 1).spans[0].size, Some(45.0));
        // The frame was measured again for the larger text.
        assert_eq!(height(&runtime), 30.0);
        assert!(
            update
                .ops
                .iter()
                .filter(|op| matches!(op, Op::Update(_)))
                .count()
                >= 2,
            "{:?}",
            update.ops
        );

        // The same factor again changes nothing.
        let update = runtime.update(&page().into_raw(), viewport());
        assert!(update.ops.is_empty(), "{:?}", update.ops);
    }

    #[test]
    fn a_new_color_scheme_updates_only_the_nodes_whose_colors_change() {
        use crate::style::Color;
        fn page() -> Widget {
            Column::new()
                .background(Color::adaptive(0xFFFF_FFFF, 0xFF00_0000))
                .child(Text::new("Adaptive"))
                .child(Text::new("Fixed").color(0xFF11_2233))
                .into()
        }
        let text_color = |runtime: &Runtime, index: usize| match &runtime.tree().children[0]
            .children[index]
            .kind
        {
            NodeKind::Leaf(LeafWidget::Text(props)) => props.color.argb(),
            other => panic!("expected text, got {other:?}"),
        };
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&page().into_raw(), viewport());
        assert_eq!(text_color(&runtime, 0), Color::TEXT.light);

        runtime.set_color_scheme(ColorScheme::Dark);
        let update = runtime.update(&page().into_raw(), viewport());

        // The column and the default-coloured text change; the text with a
        // fixed colour does not, and nothing moves.
        assert_eq!(update.ops.len(), 2, "{:?}", update.ops);
        assert!(update.ops.iter().all(|op| matches!(op, Op::Update(_))));
        assert_eq!(text_color(&runtime, 0), Color::TEXT.dark);
        assert_eq!(text_color(&runtime, 1), 0xFF11_2233);
        assert_eq!(
            runtime.tree().children[0].style.background,
            Some(Color::fixed(0xFF00_0000))
        );
    }

    #[test]
    fn a_new_typography_restyles_only_the_texts_that_use_it() {
        use crate::theme::Theme;
        use crate::typography::{TextRole, Typography};
        fn page() -> Widget {
            Column::new()
                .child(Text::new("Title").style(TextRole::HeadlineLarge))
                .child(Text::new("Fixed").size(20))
                .into()
        }
        let size = |runtime: &Runtime, index: usize| match &runtime.tree().children[0].children
            [index]
            .kind
        {
            NodeKind::Leaf(LeafWidget::Text(props)) => props.size,
            other => panic!("expected text, got {other:?}"),
        };
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&page().into_raw(), viewport());
        assert_eq!((size(&runtime, 0), size(&runtime, 1)), (32.0, 20.0));

        let mut typography = Typography::DEFAULT;
        typography.headline_large.size = 40.0;
        runtime.set_theme(Theme::DEFAULT.typography(typography));
        let update = runtime.update(&page().into_raw(), viewport());
        assert!(
            update.ops.iter().all(
                |op| !matches!(op, Op::Update(node) if node.id == runtime.tree().children[0].children[1].id)
            ),
            "{:?}",
            update.ops
        );
        assert_eq!((size(&runtime, 0), size(&runtime, 1)), (40.0, 20.0));

        // The user's text size setting multiplies the role's size.
        runtime.set_text_scale(1.5);
        runtime.update(&page().into_raw(), viewport());
        assert_eq!((size(&runtime, 0), size(&runtime, 1)), (60.0, 30.0));
    }

    #[test]
    fn a_new_theme_updates_only_the_nodes_that_use_its_roles() {
        use crate::style::Color;
        use crate::theme::{Palette, Theme};
        fn page() -> Widget {
            Column::new()
                .background(Color::BACKGROUND)
                .child(Text::new("Themed").color(Color::PRIMARY))
                .child(Text::new("Fixed").color(0xFF11_2233))
                .into()
        }
        let text_color = |runtime: &Runtime, index: usize| match &runtime.tree().children[0]
            .children[index]
            .kind
        {
            NodeKind::Leaf(LeafWidget::Text(props)) => props.color.argb(),
            other => panic!("expected text, got {other:?}"),
        };
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(&page().into_raw(), viewport());
        assert_eq!(text_color(&runtime, 0), Palette::LIGHT.primary);

        runtime.set_theme(Theme::new(
            Palette {
                primary: 0xFF63_66F1,
                ..Palette::LIGHT
            },
            Palette {
                primary: 0xFF4F_52DD,
                ..Palette::DARK
            },
        ));
        let update = runtime.update(&page().into_raw(), viewport());

        // Only the text in the primary colour changes: the background's
        // role kept its value and the fixed colour ignores the theme.
        assert_eq!(update.ops.len(), 1, "{:?}", update.ops);
        assert_eq!(text_color(&runtime, 0), 0xFF63_66F1);
        assert_eq!(text_color(&runtime, 1), 0xFF11_2233);

        runtime.set_color_scheme(ColorScheme::Dark);
        runtime.update(&page().into_raw(), viewport());
        assert_eq!(text_color(&runtime, 0), 0xFF4F_52DD);
    }
}
