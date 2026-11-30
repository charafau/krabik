//! Per-widget updates. [`update_content`] applies a node to the view that was created for it.

use crate::ios::host::Content;
use crate::ios::widgets::button::update_button;
use crate::ios::widgets::check::update_check;
use crate::ios::widgets::date_picker::update_date_picker;
use crate::ios::widgets::progress::{update_progress, update_spinner};
use crate::ios::widgets::radio_group::update_radio_group;
use crate::ios::widgets::slider::update_slider;
use crate::ios::widgets::tab_bar::update_tab_bar;
use crate::ios::widgets::text::update_label;
use crate::ios::widgets::text_field::update_field;
use crate::ios::{IosState, NodeId, ViewHandle};
use crate::render::RenderNode;
use crate::tree::NodeKind;
use crate::widgets::LeafWidget;
use objc2::MainThreadMarker;
use objc2_core_foundation::CGPoint;

pub(crate) mod button;
pub(crate) mod check;
pub(crate) mod container;
pub(crate) mod date_picker;
pub(crate) mod native_view;
pub(crate) mod pager;
pub(crate) mod progress;
pub(crate) mod radio_group;
pub(crate) mod range_slider;
pub(crate) mod refresh;
pub(crate) mod scroll;
pub(crate) mod slider;
pub(crate) mod switch;
pub(crate) mod tab_bar;
pub(crate) mod text;
pub(crate) mod text_field;

/// Applies a node's own properties to the view that was created for it.
///
/// The match on the node kind is exhaustive, so a new widget cannot be
/// created and then silently ignore later changes. Each arm expects the
/// content its creation stored; a mismatch means the node changed kind,
/// which the engine handles by recreating the view.
pub(crate) fn update_content(
    content: &mut Content,
    node: &RenderNode,
    handle: u64,
    host: u64,
    mtm: MainThreadMarker,
) {
    match &node.kind {
        NodeKind::Leaf(widget) => match (widget, content) {
            (LeafWidget::Text(props), Content::Label(label)) => update_label(label, props),
            (LeafWidget::TextField(props), Content::Field(field)) => update_field(field, props),
            (LeafWidget::Button(props), Content::Button(button)) => update_button(button, props),
            (LeafWidget::Switch(props), Content::Switch(switch)) => switch.setOn(props.checked),
            (
                LeafWidget::Checkbox(props) | LeafWidget::RadioButton(props),
                Content::Check { button, radio },
            ) => update_check(button, props, *radio),
            (
                LeafWidget::RadioGroup(props),
                Content::RadioGroup {
                    stack,
                    buttons,
                    labels,
                },
            ) => update_radio_group(stack, buttons, labels, props, handle, host, node.id, mtm),
            (LeafWidget::DatePicker(props), Content::DatePicker(picker)) => {
                update_date_picker(picker, props);
            }
            (LeafWidget::TabBar(props), Content::TabBar(control)) => update_tab_bar(control, props),
            (LeafWidget::Slider(props), Content::Slider(slider)) => update_slider(slider, props),
            (LeafWidget::NativeView(props), Content::NativeView(view)) => {
                native_view::update_native_view(view, props)
            }
            (LeafWidget::RangeSlider(props), Content::RangeSlider(slider)) => {
                range_slider::update_range_slider(slider, props)
            }
            (LeafWidget::Progress(props), Content::Progress(progress)) => {
                update_progress(progress, props);
            }
            (LeafWidget::Spinner(props), Content::Spinner(spinner)) => {
                update_spinner(spinner, props)
            }
            // Images are updated by `IosState::load_image`, which starts
            // downloads and therefore needs the state itself.
            (LeafWidget::Image(_), _) => {}
            // The stored content does not belong to this widget: the node
            // changed kind, which the engine handles by recreating the view.
            // Each widget is named, so a new one needs an arm of its own
            // above before it can be listed here.
            (LeafWidget::Text(_), _)
            | (LeafWidget::TextField(_), _)
            | (LeafWidget::Button(_), _)
            | (LeafWidget::Switch(_), _)
            | (LeafWidget::Checkbox(_) | LeafWidget::RadioButton(_), _)
            | (LeafWidget::RadioGroup(_), _)
            | (LeafWidget::DatePicker(_), _)
            | (LeafWidget::TabBar(_), _)
            | (LeafWidget::Slider(_), _)
            | (LeafWidget::RangeSlider(_), _)
            | (LeafWidget::NativeView(_), _)
            | (LeafWidget::Progress(_), _)
            | (LeafWidget::Spinner(_), _) => {}
        },
        NodeKind::Pager(props) => {
            if let Content::Pager {
                scroll,
                pages,
                selected,
                ..
            } = content
            {
                *pages = props.pages;
                let target = if props.pages == 0 {
                    0
                } else {
                    props.selected.min(props.pages - 1)
                };
                // A swipe moves the pager without changing `selected`, so the
                // page on screen is read from the scroll view. A gesture in
                // progress is left alone.
                let width = scroll.bounds().size.width;
                let settled = !scroll.isDragging() && !scroll.isDecelerating();
                let shown = if width > 0.0 && settled {
                    (scroll.contentOffset().x / width).round().max(0.0) as usize
                } else {
                    *selected
                };
                if *selected != target || shown != target {
                    *selected = target;
                    if width > 0.0 {
                        scroll.setContentOffset_animated(
                            CGPoint::new(width * target as f64, 0.0),
                            true,
                        );
                    }
                }
            }
        }
        NodeKind::Container(props) => {
            if let Content::Container {
                host,
                tap,
                long_press,
                menu_button,
                context_menu,
                gestures,
                target,
            } = content
            {
                container::update_container(
                    container::Parts {
                        host,
                        tap,
                        long_press,
                        menu_button,
                        context_menu,
                        gestures,
                        target,
                    },
                    props,
                    mtm,
                );
            }
        }
        NodeKind::Scroll(props) => {
            if let Content::Scroll { scroll, .. } = content {
                refresh::update(scroll, &props.refresh);
            }
        }
        // The rows of a recycler are updated through its data source by
        // `IosState::apply_to`.
        NodeKind::Recycler(props) => {
            if let Content::Recycler { collection, .. } = content {
                refresh::update(collection, &props.refresh);
            }
        }
        // Containers have no properties of their own.
        NodeKind::Root | NodeKind::Column | NodeKind::Row | NodeKind::Spacer | NodeKind::Stack => {}
    }
}

/// Where a new native view is being created, and where its events go.
pub(crate) struct Site {
    /// The session the view belongs to.
    pub(crate) handle: u64,
    /// The host inside that session.
    pub(crate) host: u64,
    /// The node the view is created for.
    pub(crate) node: NodeId,
    /// Proof that the view is created on the main thread.
    pub(crate) mtm: MainThreadMarker,
}

impl IosState {
    /// Creates the native view of a widget and wires it to its events. Its
    /// properties are applied by the `update_content` call that follows
    /// every creation, so creating and updating cannot drift apart.
    pub(crate) fn create_widget(
        &mut self,
        widget: &LeafWidget,
        node: &RenderNode,
        site: &Site,
    ) -> ViewHandle {
        match widget {
            LeafWidget::Text(_) => text::create(node, site),
            LeafWidget::Button(_) => button::create(node, site),
            LeafWidget::TextField(_) => text_field::create(node, site),
            LeafWidget::Switch(_) => switch::create(node, site),
            LeafWidget::Checkbox(_) => check::create(node, site, false),
            LeafWidget::RadioButton(_) => check::create(node, site, true),
            LeafWidget::RadioGroup(_) => radio_group::create(node, site),
            LeafWidget::TabBar(_) => tab_bar::create(node, site),
            LeafWidget::DatePicker(_) => date_picker::create(node, site),
            LeafWidget::Slider(_) => slider::create(node, site),
            LeafWidget::RangeSlider(_) => range_slider::create(node, site),
            LeafWidget::NativeView(_) => native_view::create(node, site),
            LeafWidget::Progress(_) => progress::create(node, site),
            LeafWidget::Spinner(_) => progress::create_spinner(node, site),
            LeafWidget::Image(props) => self.create_image(props, node, site.mtm),
        }
    }
}
