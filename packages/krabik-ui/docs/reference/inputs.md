# Inputs

Inputs are the widgets the user changes: text, on/off states, choices, numbers and dates. Every
one of them is controlled. The value lives in the application's state, the widget shows the value
it is given, and an event reports what the user asked for. Nothing changes on screen until the
next view passes the new value back. Some inputs are native controls; others are composed from
other widgets and say so below.

## TextField

A native text input for a line of text, such as a name, a message or a password.

**Android:** `KrabikTextInput` (an `EditText`) · **iOS:** a borderless `UITextField` inside a
`UIView`

**Create:** `TextField::new(value: impl Into<String>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `placeholder` | `impl Into<String>` | `""` | The hint shown while the input is empty. |
| `multiline` | `bool` | `false` | Accepts several lines. Android only. |
| `secure` | `bool` | `false` | Obscures the text, for a password. |
| `keyboard` | `KeyboardType` | `Text` | The keyboard: `Text`, `Email`, `Number` or `Phone`. |
| `ime_action` | `ImeAction` | `Default` | The action key: `Default`, `Done`, `Next`, `Search` or `Send`. |
| `size` | `impl IntoPoints` | `16` | Font size in points. |
| `color` | `impl Into<Color>` | `Color::TEXT` | Text color. |
| `weight` / `bold()` | `FontWeight` | `Normal` | Font weight. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `String` | The text changed; carries the whole new text. |
| `on_submit` | none (a message) | The keyboard's action key was pressed. |
| `on_focus` | `bool` | The input gained (`true`) or lost (`false`) focus. |

```rust,ignore
TextField::new(&self.name)
    .placeholder("Your name")
    .ime_action(ImeAction::Done)
    .on_change(Msg::Name)
    .on_submit(Msg::Save)
    .width_percent(1.0)
```

**Notes:** the field is as large as its text, or its placeholder while it is empty, on one line
unless `multiline`. Give it a width, usually `.width_percent(1.0)`, or it shrinks to a short
text. iOS ignores `multiline`: a `UITextField` is always one line. On Android `secure` replaces
the chosen keyboard with a text keyboard. `TextField::value()` reads the text back from a
builder.

Source: [`rust/src/widgets/text_field.rs`](../../rust/src/widgets/text_field.rs) · Showcase page:
"Text field"

## SearchBar

A rounded text field with a search icon and a button that clears the text.

**Android:** composed (`EditText` for the text) · **iOS:** composed (`UITextField` for the text)

**Create:** `SearchBar::new(value: impl Into<String>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `placeholder` | `impl Into<String>` | `""` | The hint shown while the bar is empty. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `String` | The text changed, or the clear button was tapped (an empty text). |
| `on_submit` | none (a message) | The keyboard's search key was pressed. |

```rust,ignore
SearchBar::new(&self.query)
    .placeholder("Search notes")
    .on_change(Msg::Query)
    .on_submit(Msg::Search)
    .width_percent(1.0)
```

**Notes:** built from a `Row` of an icon `Image`, a `TextField` and an `IconButton`, in a
48 point tall shell with fully rounded ends on the surface color. The modifiers style that
shell, so `.height(..)` or `.background(..)` replace the defaults. The clear button appears only
while there is text and `on_change` is set. The action key is always "Search". Give the bar a
width.

Source: [`rust/src/widgets/search_bar.rs`](../../rust/src/widgets/search_bar.rs) · Showcase
page: "Composed inputs"

## Autocomplete

A text field that lists the options matching what was typed under it.

**Android:** composed (`EditText` for the text) · **iOS:** composed (`UITextField` for the text)

**Create:** `Autocomplete::new(value: impl Into<String>, options: impl IntoIterator<Item = impl Into<String>>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `placeholder` | `impl Into<String>` | `""` | The hint shown while the field is empty. |
| `max_suggestions` | `usize` | `5` | How many suggestions are shown at most. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `String` | The text changed; also a tapped suggestion when `on_select` is not set. |
| `on_select` | `String` | A suggestion was tapped. |

```rust,ignore
Autocomplete::new(&self.city, ["Kraków", "Kyoto", "Oslo"])
    .placeholder("City")
    .on_change(Msg::City)
    .width_percent(1.0)
```

**Notes:** an option is offered while it contains the trimmed text, ignoring case, and is not
the text itself, so nothing is offered for an empty text or an exact match. The suggestions are
a bordered `Column` under the field and push what follows down; they do not float over it. Each
suggestion row is keyed by its text, so the options should be distinct. Give the widget a width.

Source: [`rust/src/widgets/autocomplete.rs`](../../rust/src/widgets/autocomplete.rs) · Showcase
page: "Composed inputs"

## Switch

A native on/off switch for a setting that takes effect at once.

**Android:** `KrabikSwitch` (an `android.widget.Switch`) · **iOS:** `UISwitch`

**Create:** `Switch::new(checked: bool)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `checked` | `bool` | the `new` argument | Whether the switch is on. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_toggle` | `bool` | The user flipped the switch; carries the new state. |

```rust,ignore
Row::new()
    .align_items(Align::Center)
    .child(Text::new("Notifications"))
    .child(Spacer::new())
    .child(
        Switch::new(self.notifications)
            .on_toggle(Msg::Notifications)
            .accessibility_label("Notifications"),
    )
```

**Notes:** a switch has no label; put a `Text` beside it and give the switch an
`accessibility_label`. It keeps the native control's size, measured from the platform, unless a
width or height is set.

Source: [`rust/src/widgets/switch.rs`](../../rust/src/widgets/switch.rs) · Showcase page:
"Switch"

## Checkbox

A native checkbox with a label, for an option that is on or off independently of the others.

**Android:** `KrabikCheckBox` (a `CheckBox`) · **iOS:** `UIButton` with the SF Symbols `square`
and `checkmark.square.fill`

**Create:** `Checkbox::new(label: impl Into<String>, checked: bool)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `checked` | `bool` | the `new` argument | Whether the box is checked. |
| `size` | `impl IntoPoints` | `16` | Label font size in points. |
| `color` | `impl Into<Color>` | `Color::TEXT` | Label color. |
| `weight` / `bold()` | `FontWeight` | `Normal` | Label font weight. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_toggle` | `bool` | The user tapped the box; carries the new state. |

```rust,ignore
Checkbox::new("Wi-Fi", self.wifi).on_toggle(Msg::Wifi)
```

**Notes:** as wide as the 20 point box, a 28 point gap and the label; at least 48 points tall.
The label is shown on one line (Android ends it with an ellipsis), but it is measured as
wrapping text, so a long label in a narrow place gets more height than the one line it shows. The label
is also the accessibility label.

Source: [`rust/src/widgets/check.rs`](../../rust/src/widgets/check.rs) · Showcase page:
"Checkbox"

## RadioButton

A single native radio button with a label; the application keeps a set of them exclusive.

**Android:** `KrabikRadioButton` (a `RadioButton`) · **iOS:** `UIButton` with the SF Symbols
`circle` and `smallcircle.filled.circle`

**Create:** `RadioButton::new(label: impl Into<String>, checked: bool)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `checked` | `bool` | the `new` argument | Whether the button is selected. |
| `size` | `impl IntoPoints` | `16` | Label font size in points. |
| `color` | `impl Into<Color>` | `Color::TEXT` | Label color. |
| `weight` / `bold()` | `FontWeight` | `Normal` | Label font weight. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_toggle` | `bool` | The user tapped the button; carries the new state. |

```rust,ignore
Column::new()
    .child(RadioButton::new("Small", self.choice == 0).on_toggle(|_| Msg::Size(0)))
    .child(RadioButton::new("Large", self.choice == 1).on_toggle(|_| Msg::Size(1)))
```

**Notes:** radio buttons do not know about each other. Mutual exclusion is application state,
usually one index, so most handlers ignore the payload. For a plain list of options use
[`RadioGroup`](#radiogroup). Sizes itself like a `Checkbox`.

Source: [`rust/src/widgets/check.rs`](../../rust/src/widgets/check.rs) · Showcase page: "Radio
buttons"

## RadioGroup

A native group of radio buttons of which one is selected.

**Android:** `KrabikRadioGroup` (a `RadioGroup` of `RadioButton`s) · **iOS:** a vertical
`UIStackView` of `UIButton`s drawn like `RadioButton`

**Create:** `RadioGroup::new(options: impl IntoIterator<Item = impl Into<String>>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `selected` | `usize` | none selected | The index of the selected option. |
| `spacing` | `impl IntoPoints` | `8` | Space between two options in points. |
| `size` | `impl IntoPoints` | `16` | Label font size in points. |
| `color` | `impl Into<Color>` | `Color::TEXT` | Color of the labels and indicators. |
| `weight` / `bold()` | `FontWeight` | `Normal` | Label font weight. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize` | The user picked an option; carries its index. |

```rust,ignore
RadioGroup::new(["Small", "Medium", "Large"])
    .selected(self.size)
    .on_select(Msg::Size)
```

**Notes:** the options are stacked vertically; the group is as wide as the widest option, and
each option is at least 48 points tall. Android draws the labels regular or bold only; iOS uses
the exact weight.

Source: [`rust/src/widgets/radio_group.rs`](../../rust/src/widgets/radio_group.rs) · Showcase
page: "Radio group"

## Slider

A native slider for a value in a range, such as a volume.

**Android:** `KrabikSeekBar` (a `SeekBar`) · **iOS:** `UISlider`

**Create:** `Slider::new(value: f32)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `min` | `f32` | `0.0` | The lowest value. |
| `max` | `f32` | `1.0` | The highest value. |
| `step` | `f32` | continuous | The interval values snap to; zero or less means continuous. |
| `color` | `impl Into<Color>` | `Color::ACCENT` | Color of the active track and thumb. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `f32` | The user moved the thumb; carries the value, snapped to the range and step. |

```rust,ignore
Slider::new(self.volume)
    .min(0.0)
    .max(100.0)
    .step(10.0)
    .on_change(Msg::Volume)
    .width_percent(1.0)
```

**Notes:** fills the width it is given (200 points when nothing limits it) and is 40 points
tall. `min`, `max` and `step` take an `f32`, so `.max(100)` does not compile; write `100.0`. iOS tints only the active track, not the
thumb.

Source: [`rust/src/widgets/slider.rs`](../../rust/src/widgets/slider.rs) · Showcase page:
"Slider"

## RangeSlider

A slider with two thumbs, for choosing a range such as a price from and to.

**Android:** `KrabikRangeSlider` (a Material Components `RangeSlider`) · **iOS:**
`KrabikRangeSlider` (a `UIControl` in `shared/ios/KrabikRangeSlider.swift`)

**Create:** `RangeSlider::new(low: f32, high: f32)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `min` | `impl IntoPoints` | `0` | The smallest value. |
| `max` | `impl IntoPoints` | `1` | The largest value. |
| `step` | `f32` | continuous | The distance between the values a thumb rests on; zero or less means continuous. |
| `color` | `impl Into<Color>` | `Color::ACCENT` | Color of the track between the thumbs; Android also tints the thumbs. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `(f32, f32)` | A thumb moved; carries both values, lower first, snapped to the range and step. |

```rust,ignore
RangeSlider::new(self.low, self.high)
    .max(500)
    .step(10.0)
    .on_change(|(low, high)| Msg::Price(low, high))
    .width_percent(1.0)
```

**Notes:** fills the width it is given (200 points when nothing limits it) and is 48 points
tall. A thumb cannot pass the other. The native thumbs move freely and settle on the snapped
values when the application passes them back. `min` and `max` accept integers but `step` does
not: write `.step(10.0)`. The iOS app must include `KrabikRangeSlider.swift`; without it an empty
control is shown and an error is logged.

Source: [`rust/src/widgets/range_slider.rs`](../../rust/src/widgets/range_slider.rs),
[`KrabikRangeSlider.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikRangeSlider.kt),
[`KrabikRangeSlider.swift`](../../shared/ios/KrabikRangeSlider.swift) · Showcase page: "Menus &
choices"

## NumberStepper

A number between a minus and a plus button, for a small count such as a quantity.

**Android:** composed · **iOS:** composed

**Create:** `NumberStepper::new(value: f32)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `min` | `impl IntoPoints` | `0` | The smallest value. |
| `max` | `impl IntoPoints` | `100` | The largest value. |
| `step` | `f32` | `1.0` | How far one press moves the value. A fraction also shows that many digits after the point, up to three. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `f32` | Minus or plus was pressed; carries the value asked for. |

```rust,ignore
NumberStepper::new(self.quantity as f32)
    .min(1)
    .max(10)
    .on_change(|value| Msg::Quantity(value as u32))
```

**Notes:** built from a `Row` of two `IconButton`s ("Decrease" and "Increase" to a screen reader)
and a centred `Text` at least 32 points wide. A button that would leave the range is dimmed and
does nothing. A value outside the range is shown as it is. Reported values are rounded to the
shown digits, so pressing plus three times from 0 with a step of 0.1 gives 0.3.

Source: [`rust/src/widgets/number_stepper.rs`](../../rust/src/widgets/number_stepper.rs) ·
Showcase page: "Composed inputs"

## DatePicker

A native picker for a date, a time of day, or both.

**Android:** `KrabikDatePicker` (a `FrameLayout`: a field that opens `DatePickerDialog`,
`TimePickerDialog` or an `AlertDialog` with both, or inline `DatePicker` / `TimePicker` views) ·
**iOS:** `UIDatePicker` in the compact or inline style

**Create:** `DatePicker::new(date: DateValue)`, `DatePicker::time(time: TimeValue)`,
`DatePicker::date_time(date: DateValue, time: TimeValue)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `mode` | `DatePickerMode` | `Compact` | `Compact`: a field that opens the picker. `Inline`: the picker always visible. |
| `range` | `DateValue, DateValue` | no bounds | Inclusive date bounds. |
| `time_range` | `TimeValue, TimeValue` | no bounds | Inclusive time bounds. |
| `size` | `impl IntoPoints` | `16` | Font size of the compact field. Android only. |
| `color` | `impl Into<Color>` | `Color::TEXT` | Text color of the compact field. Android only. |
| `weight` / `bold()` | `FontWeight` | `Normal` | Font weight of the compact field; regular or bold. Android only. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_change` | `DatePickerValue` | The user picked a value; `Date`, `Time` or `DateTime` to match the constructor, clamped to the ranges. |

```rust,ignore
DatePicker::new(self.date)
    .range(DateValue::new(2026, 1, 1), DateValue::new(2026, 12, 31))
    .on_change(Msg::Date)
```

**Notes:** a compact picker is 48 points tall and 200 points wide for a date, 120 for a time and
240 for both. An inline picker is as wide as it may be up to 320, 240 or 360 points, and 320, 240
or 480 points tall. A range whose bounds are reversed is ignored. `DateValue::new` and
`TimeValue::new` clamp their parts into range but do not check that a day exists in its month.
Android's time pickers use the 24-hour clock, and its date-and-time dialog has an English title.

Source: [`rust/src/widgets/date_picker.rs`](../../rust/src/widgets/date_picker.rs),
[`KrabikDatePicker.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikDatePicker.kt) ·
Showcase page: "Date picker"

## Dropdown

A field that shows the chosen option and opens a menu to choose another.

**Android:** composed; the menu is a `PopupMenu` · **iOS:** composed; the menu is a `UIMenu`

**Create:** `Dropdown::new(options: impl IntoIterator<Item = impl Into<String>>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `selected` | `impl Into<Option<usize>>` | `None` | The index of the option shown; `None` shows the placeholder. |
| `placeholder` | `impl Into<String>` | `""` | The text shown while no option is chosen. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize` | The user picked a line of the menu; carries its index. |

```rust,ignore
Dropdown::new(["Poland", "Japan", "Norway"])
    .selected(self.country)
    .placeholder("Country")
    .on_select(Msg::Country)
    .width(220)
```

**Notes:** a bordered [container with a menu](menus.md#menu) holding the shown text and a down
arrow; at least 120 points wide and 48 tall. The menu marks the current option. An index past the
end shows the placeholder. With no options the field opens nothing.

Source: [`rust/src/widgets/menu.rs`](../../rust/src/widgets/menu.rs) · Showcase page: "Menus &
choices"

## SegmentedControl

Two to five options side by side, of which one is picked; for a setting.

**Android:** composed · **iOS:** composed

**Create:** `SegmentedControl::new(options: impl IntoIterator<Item = impl Into<String>>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `selected` | `usize` | `0` | The index of the picked option. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize` | The user tapped an option that was not picked; carries its index. |

```rust,ignore
SegmentedControl::new(["Day", "Week", "Month"])
    .selected(self.range)
    .on_select(Msg::Range)
    .width_percent(1.0)
```

**Notes:** a `Row` of tappable containers with 14 point labels on the surface color; the picked
one is raised on the background color with a semibold label. It is 36 points tall and the
segments share its width equally, so give it a width. Nothing limits the number of options to
five. An index past the end shows no option picked. For views that are swiped between, use
`TabsView`.

Source: [`rust/src/widgets/segmented_control.rs`](../../rust/src/widgets/segmented_control.rs) ·
Showcase page: "Menus & choices"
