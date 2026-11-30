//! The public UI vocabulary: widgets, layout values and decoration.
//!
//! Everything an application needs to describe its interface is re-exported
//! here; the definitions live in [`crate::widgets`] and [`crate::style`].

pub use crate::message::Handler;
pub use crate::style::*;
pub use crate::theme::{Palette, Theme, ThemeMode, ThemeRole};
pub use crate::typography::{TextRole, TextStyle, Typography};
pub(crate) use crate::widget::WidgetKind;
pub use crate::widget::{RawWidget, Widget};
pub use crate::widgets::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_convert_into_elements() {
        let element: Widget = Column::new()
            .spacing(8)
            .padding(16)
            .child(Text::new("Hello").bold())
            .child(Button::new("Click").on_click(()))
            .into();

        assert_eq!(element.children().len(), 2);
        assert_eq!(element.style.gap, 8.0);
        assert_eq!(element.style.padding, EdgeInsets::all(16.0));

        let WidgetKind::Leaf(LeafWidget::Text(text)) = &element.children()[0].kind else {
            panic!("expected text");
        };
        assert_eq!(text.content, "Hello");
        assert_eq!(text.weight, FontWeight::Bold);

        let WidgetKind::Leaf(LeafWidget::Button(button)) = &element.children()[1].kind else {
            panic!("expected button");
        };
        assert_eq!(button.label, "Click");
        assert!(button.on_click.is_set());
    }

    #[test]
    fn spacer_grows_by_default() {
        let element: Widget = Spacer::new().into();
        assert_eq!(element.style.grow, 1.0);
        assert!(element.children().is_empty());
    }

    #[test]
    fn keys_are_kept_on_the_element() {
        let element: Widget = Text::new("a").key("first").into();
        assert_eq!(element.key(), Some("first"));
    }

    #[test]
    fn switch_keeps_its_state_and_action() {
        let element: Widget = Switch::new(true).on_toggle(|_| ()).into();

        let WidgetKind::Leaf(LeafWidget::Switch(props)) = &element.kind else {
            panic!("expected switch");
        };
        assert!(props.checked);
        assert!(props.on_toggle.is_set());
    }

    #[test]
    fn radio_group_keeps_options_and_selection() {
        let element: Widget = RadioGroup::new(["Small", "Medium", "Large"])
            .selected(1)
            .on_select(|_| ())
            .spacing(12)
            .into();

        let WidgetKind::Leaf(LeafWidget::RadioGroup(props)) = &element.kind else {
            panic!("expected radio group");
        };
        assert_eq!(props.options, ["Small", "Medium", "Large"]);
        assert_eq!(props.selected, Some(1));
        assert!(props.on_select.is_set());
        assert_eq!(props.spacing, 12.0);
    }

    #[test]
    fn an_icon_is_a_small_image_in_the_text_color() {
        let element: Widget = Image::icon(Icon::new().shared("add")).into();
        let WidgetKind::Leaf(LeafWidget::Image(props)) = &element.kind else {
            panic!("expected an image");
        };
        assert_eq!(props.source, ImageSource::Icon(Icon::new().shared("add")));
        assert_eq!(props.tint, Some(Color::TEXT));
        // Unsized, it measures as 24 points square, with no measurer asked.
        let size = LeafWidget::Image(props.clone())
            .intrinsic_size(None, &crate::engine::measure::ApproximateMeasure);
        assert_eq!((size.width, size.height), (24.0, 24.0));

        let element: Widget = Image::icon(Icon::new().sf("plus"))
            .size(16)
            .tint(Color::ACCENT)
            .into();
        assert_eq!(element.style.width, Length::Points(16.0));
        assert_eq!(element.style.height, Length::Points(16.0));
        let WidgetKind::Leaf(LeafWidget::Image(props)) = &element.kind else {
            panic!("expected an image");
        };
        assert_eq!(props.tint, Some(Color::ACCENT));
        // An ordinary image has no tint.
        let element: Widget = Image::new(ImageSource::asset("a.png")).into();
        let WidgetKind::Leaf(LeafWidget::Image(props)) = &element.kind else {
            panic!("expected an image");
        };
        assert_eq!(props.tint, None);
    }

    #[test]
    fn a_wrap_is_a_row_that_wraps() {
        let element: Widget = Wrap::new()
            .spacing(8)
            .run_spacing(4)
            .child(Text::new("a"))
            .into();
        assert!(matches!(element.kind, WidgetKind::Row));
        assert!(element.style.wrap);
        assert_eq!(element.style.gap, 8.0);
        assert_eq!(element.style.run_gap, Some(4.0));
    }

    #[test]
    fn slider_step_is_optional() {
        let element: Widget = Slider::new(0.5).step(0.25).into();
        let WidgetKind::Leaf(LeafWidget::Slider(props)) = &element.kind else {
            panic!("expected slider");
        };
        assert_eq!(props.step, Some(0.25));

        let element: Widget = Slider::new(0.5).step(0.0).into();
        let WidgetKind::Leaf(LeafWidget::Slider(props)) = &element.kind else {
            panic!("expected slider");
        };
        assert_eq!(props.step, None);
    }

    #[test]
    fn slider_values_snap_to_the_step() {
        assert_eq!(snap_slider_value(37.0, 0.0, 100.0, Some(10.0)), 40.0);
        assert_eq!(snap_slider_value(34.0, 0.0, 100.0, Some(10.0)), 30.0);
        assert_eq!(snap_slider_value(9.0, 1.0, 5.0, Some(1.0)), 5.0);
        assert_eq!(snap_slider_value(0.5, 1.0, 5.0, Some(1.0)), 1.0);
        assert_eq!(snap_slider_value(37.0, 0.0, 100.0, None), 37.0);
        assert_eq!(snap_slider_value(-4.0, 0.0, 100.0, None), 0.0);
        assert_eq!(snap_slider_value(140.0, 0.0, 100.0, None), 100.0);
    }

    #[test]
    fn indeterminate_progress_is_a_spinner() {
        let element: Widget = ProgressIndicator::indeterminate().color(0xFF00_897B).into();
        let WidgetKind::Leaf(LeafWidget::Spinner(props)) = &element.kind else {
            panic!("expected spinner");
        };
        assert_eq!(props.color, Color::fixed(0xFF00_897B));
    }

    #[test]
    fn dates_format_and_clamp() {
        assert_eq!(DateValue::new(2026, 11, 12).to_string(), "2026-11-12");
        assert_eq!(DateValue::new(2026, 0, 0), DateValue::new(2026, 1, 1));
        assert_eq!(DateValue::new(2026, 13, 40), DateValue::new(2026, 12, 31));
    }

    #[test]
    fn times_format_and_clamp() {
        assert_eq!(TimeValue::new(9, 5).to_string(), "09:05");
        assert_eq!(TimeValue::new(30, 90), TimeValue::new(23, 59));
    }

    #[test]
    fn picker_values_clamp_to_their_ranges() {
        let date_range = Some((DateValue::new(2026, 1, 10), DateValue::new(2026, 1, 20)));
        let time_range = Some((TimeValue::new(9, 0), TimeValue::new(17, 0)));

        assert_eq!(
            DatePickerValue::Date(DateValue::new(2025, 12, 31)).clamped(date_range, time_range),
            DatePickerValue::Date(DateValue::new(2026, 1, 10))
        );
        assert_eq!(
            DatePickerValue::Time(TimeValue::new(18, 30)).clamped(date_range, time_range),
            DatePickerValue::Time(TimeValue::new(17, 0))
        );
        assert_eq!(
            DatePickerValue::DateTime {
                date: DateValue::new(2026, 1, 20),
                time: TimeValue::new(18, 30),
            }
            .clamped(date_range, time_range),
            DatePickerValue::DateTime {
                date: DateValue::new(2026, 1, 20),
                time: TimeValue::new(17, 0),
            }
        );
        // A range whose bounds are reversed is ignored.
        assert_eq!(
            DatePickerValue::Time(TimeValue::new(12, 0))
                .clamped(None, Some((TimeValue::new(17, 0), TimeValue::new(9, 0)))),
            DatePickerValue::Time(TimeValue::new(12, 0))
        );
    }

    #[test]
    fn time_and_datetime_pickers_keep_their_ranges() {
        let element: Widget = DatePicker::time(TimeValue::new(10, 30))
            .time_range(TimeValue::new(9, 0), TimeValue::new(17, 0))
            .on_change(|_| ())
            .into();
        let WidgetKind::Leaf(LeafWidget::DatePicker(props)) = &element.kind else {
            panic!("expected date picker");
        };
        assert_eq!(props.value, DatePickerValue::Time(TimeValue::new(10, 30)));
        assert_eq!(
            props.time_range,
            Some((TimeValue::new(9, 0), TimeValue::new(17, 0)))
        );

        let element: Widget =
            DatePicker::date_time(DateValue::new(2026, 11, 12), TimeValue::new(10, 30))
                .range(DateValue::new(2026, 11, 1), DateValue::new(2026, 11, 30))
                .into();
        let WidgetKind::Leaf(LeafWidget::DatePicker(props)) = &element.kind else {
            panic!("expected date picker");
        };
        assert_eq!(
            props.value,
            DatePickerValue::DateTime {
                date: DateValue::new(2026, 11, 12),
                time: TimeValue::new(10, 30),
            }
        );
        assert_eq!(
            props.date_range,
            Some((DateValue::new(2026, 11, 1), DateValue::new(2026, 11, 30)))
        );
    }

    #[test]
    fn tab_bar_keeps_tabs_selection_and_action() {
        let element: Widget = TabBar::new(["Day", "Week", "Month"])
            .selected(2)
            .on_select(|_| ())
            .into();
        let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &element.kind else {
            panic!("expected tab bar");
        };
        assert_eq!(props.tabs, ["Day", "Week", "Month"]);
        assert_eq!(props.selected, 2);
        assert!(props.on_select.is_set());
    }

    #[test]
    fn tabs_compose_a_bar_above_their_content() {
        let element: Widget = Tabs::new(["One", "Two"])
            .selected(1)
            .on_select(|_| ())
            .child(Text::new("content"))
            .into();

        assert_eq!(element.children.len(), 2);
        let WidgetKind::Leaf(LeafWidget::TabBar(props)) = &element.children[0].kind else {
            panic!("expected tab bar");
        };
        assert_eq!(props.tabs, ["One", "Two"]);
        assert_eq!(props.selected, 1);
        assert!(props.on_select.is_set());
        assert!(matches!(
            element.children[1].kind,
            WidgetKind::Leaf(LeafWidget::Text(_))
        ));
    }

    #[test]
    fn lists_keep_their_row_transition() {
        let list: Widget = List::new(vec!["a", "b"])
            .key(|value| value.to_string())
            .row(|value| Text::new(*value).into())
            .recycled()
            .row_transition(180)
            .into();
        let WidgetKind::List(props) = &list.kind else {
            panic!("expected list");
        };
        assert_eq!(props.row_transition_ms, 180);

        let plain: Widget = List::new(vec!["a"])
            .key(|value| value.to_string())
            .row(|value| Text::new(*value).into())
            .into();
        let WidgetKind::List(props) = &plain.kind else {
            panic!("expected list");
        };
        assert_eq!(props.row_transition_ms, 0);
    }

    #[test]
    fn disabled_decoration_is_dimmed_without_changing_rgb() {
        assert_eq!(
            dim_color(Color::fixed(0xFF21_96F3), true),
            Color::fixed(0xFF21_96F3)
        );
        assert_eq!(
            dim_color(Color::fixed(0xFF21_96F3), false),
            Color::fixed(0x6621_96F3)
        );
        // A translucent color keeps its own alpha as the base.
        assert_eq!(
            dim_color(Color::fixed(0x8021_96F3), false),
            Color::fixed(0x3321_96F3)
        );
    }

    #[test]
    fn style_builders_store_animations() {
        let element: Widget = Button::new("Animate")
            .animate(320)
            .animation_curve(AnimationCurve::EaseOut)
            .into();
        assert_eq!(
            element.style.animation,
            Some(Animation::new(320).curve(AnimationCurve::EaseOut))
        );

        let element: Widget = Text::new("Fade")
            .animation_curve(AnimationCurve::Linear)
            .into();
        assert_eq!(
            element.style.animation,
            Some(Animation::new(Animation::DEFAULT_DURATION_MS).curve(AnimationCurve::Linear))
        );
    }

    #[test]
    fn custom_curves_and_enter_exit_transitions_are_stored() {
        let element: Widget = Button::new("Motion")
            .animation(Animation::new(400).curve(AnimationCurve::cubic_bezier(0.2, 0.9, 0.3, 1.0)))
            .animate_enter(200)
            .enter_curve(AnimationCurve::spring(0.7, 0.35))
            .animate_exit(160)
            .exit_curve(AnimationCurve::EaseIn)
            .into();

        let animation = element.style.animation.as_ref().unwrap();
        assert_eq!(
            animation.curve,
            AnimationCurve::cubic_bezier(0.2, 0.9, 0.3, 1.0)
        );
        let enter = element.style.enter.as_ref().unwrap();
        assert_eq!(enter.duration_ms, 200);
        assert_eq!(enter.curve, AnimationCurve::spring(0.7, 0.35));
        let exit = element.style.exit.as_ref().unwrap();
        assert_eq!(exit.duration_ms, 160);
        assert_eq!(exit.curve, AnimationCurve::EaseIn);
    }

    #[test]
    fn pager_and_tabs_view_keep_pages_and_selection() {
        let pager: Widget = Pager::new()
            .selected(1)
            .on_select(|_| ())
            .child(Text::new("one"))
            .child(Text::new("two"))
            .into();
        let WidgetKind::Pager(props) = &pager.kind else {
            panic!("expected pager");
        };
        assert_eq!(props.selected, 1);
        assert!(props.on_select.is_set());
        assert_eq!(pager.children.len(), 2);

        let tabs: Widget = TabsView::new(["One", "Two"])
            .selected(1)
            .on_select(|_| ())
            .child(Text::new("one"))
            .child(Text::new("two"))
            .into();
        assert_eq!(tabs.children.len(), 2);
        let WidgetKind::Leaf(LeafWidget::TabBar(bar)) = &tabs.children[0].kind else {
            panic!("expected tab bar");
        };
        assert_eq!(bar.selected, 1);
        let WidgetKind::Pager(pager) = &tabs.children[1].kind else {
            panic!("expected pager");
        };
        assert_eq!(pager.selected, 1);
        assert_eq!(tabs.children[1].children.len(), 2);
    }

    #[test]
    fn icons_prefer_platform_names_over_the_shared_name() {
        let icon = Icon::new().shared("home").drawable("ic_home");
        assert_eq!(icon.android_name(), Some("ic_home"));
        assert_eq!(icon.ios_name(), Some("home"));

        let icon = Icon::new().shared("home").sf("house.fill");
        assert_eq!(icon.android_name(), Some("home"));
        assert_eq!(icon.ios_name(), Some("house.fill"));
    }

    #[test]
    fn date_picker_keeps_its_mode_and_action() {
        let element: Widget = DatePicker::new(DateValue::new(2026, 11, 12))
            .mode(DatePickerMode::Inline)
            .on_change(|_| ())
            .into();

        let WidgetKind::Leaf(LeafWidget::DatePicker(props)) = &element.kind else {
            panic!("expected date picker");
        };
        assert_eq!(
            props.value,
            DatePickerValue::Date(DateValue::new(2026, 11, 12))
        );
        assert_eq!(props.mode, DatePickerMode::Inline);
        assert!(props.on_change.is_set());
    }

    #[test]
    fn the_view_macro_builds_the_same_tree_as_the_builders() {
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {
            Add,
            Name(String),
        }
        let items = ["a", "b"];
        let show_hint = true;

        let from_macro: Widget<Msg> = crate::view! {
            Column(padding: 16, spacing: 8) {
                Text("Title", size: 20, bold)
                Row {
                    TextField("", placeholder: "Name", on_change: Msg::Name)
                    Button("Add", on_click: Msg::Add).enabled(false)
                }
                if show_hint {
                    Text("Hint")
                } else {
                    Spacer
                }
                for item in items {
                    Text(item, key: item)
                }
                match items.len() {
                    0 => Text("Empty"),
                    _ => {}
                }
                footer()
            }
        };

        fn footer() -> Text<Msg> {
            Text::new("Footer")
        }
        let by_hand: Widget<Msg> = Column::new()
            .padding(16)
            .spacing(8)
            .child(Text::new("Title").size(20).bold())
            .child(
                Row::new()
                    .child(TextField::new("").placeholder("Name").on_change(Msg::Name))
                    .child(Button::new("Add").on_click(Msg::Add).enabled(false)),
            )
            .child(Text::new("Hint"))
            .child(Text::new("a").key("a"))
            .child(Text::new("b").key("b"))
            .child(footer())
            .into();

        assert_eq!(from_macro.into_raw(), by_hand.into_raw());
    }

    /// A screen's root is often a choice between whole trees, and its rows
    /// often need a value worked out first; the layout shorthands are the
    /// longer calls they stand for.
    #[test]
    fn the_view_macro_takes_a_root_match_lets_and_shorthands() {
        enum Load {
            Loading,
            Ready(Vec<&'static str>),
        }
        fn screen(load: &Load) -> Widget<()> {
            crate::view! {
                match load {
                    Load::Loading => Column(.fill, .center) { Spacer },
                    Load::Ready(items) => {
                        let count = items.len();
                        Column(.fill_width, spacing: 8) {
                            let title = format!("{count} items");
                            Text(title)
                            for item in items {
                                Text(*item)
                            }
                        }
                    }
                }
            }
        }

        let loading: Widget<()> = Column::new()
            .width_percent(1.0)
            .height_percent(1.0)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(Spacer::new())
            .into();
        assert_eq!(screen(&Load::Loading).into_raw(), loading.into_raw());

        let ready: Widget<()> = Column::new()
            .width_percent(1.0)
            .spacing(8)
            .child(Text::new("2 items"))
            .child(Text::new("a"))
            .child(Text::new("b"))
            .into();
        assert_eq!(
            screen(&Load::Ready(vec!["a", "b"])).into_raw(),
            ready.into_raw()
        );

        let shown = true;
        let from_if: Widget<()> = crate::view! {
            if shown { Text("Shown") } else { Spacer }
        };
        let text: Widget<()> = Text::new("Shown").into();
        assert_eq!(from_if.into_raw(), text.into_raw());
    }

    #[test]
    fn colors_follow_the_color_scheme() {
        const CARD: Color = Color::adaptive(0xFFF4_F4F4, 0xFF1E_1E1E);
        assert_eq!(CARD.resolve(ColorScheme::Light).argb(), 0xFFF4_F4F4);
        assert_eq!(CARD.resolve(ColorScheme::Dark).argb(), 0xFF1E_1E1E);
        // A plain number is the same in both appearances.
        let fixed: Color = 0xFF21_96F3.into();
        assert_eq!(fixed.resolve(ColorScheme::Dark).argb(), 0xFF21_96F3);
        // Dimming keeps both values.
        assert_eq!(
            dim_color(Color::adaptive(0xFF00_0000, 0xFFFF_FFFF), false),
            Color::adaptive(0x6600_0000, 0x66FF_FFFF)
        );
    }
    /// The macro turns settings into method calls, so the text styles and
    /// the second constructor need nothing from it.
    #[test]
    fn the_view_macro_takes_text_styles_and_rich_text() {
        let from_macro: Widget = crate::view! {
            Column {
                Text(
                    "Title",
                    weight: FontWeight::Medium,
                    italic,
                    underline,
                    letter_spacing: 1,
                    line_height: 24,
                    font: Font::asset("Display.ttf"),
                )
                Text::rich([Span::new("a"), Span::new("b").bold()], size: 14)
            }
        };
        let by_hand: Widget = Column::new()
            .child(
                Text::new("Title")
                    .weight(FontWeight::Medium)
                    .italic()
                    .underline()
                    .letter_spacing(1)
                    .line_height(24)
                    .font(Font::asset("Display.ttf")),
            )
            .child(Text::rich([Span::new("a"), Span::new("b").bold()]).size(14))
            .into();

        assert_eq!(from_macro.into_raw(), by_hand.into_raw());
    }
}
