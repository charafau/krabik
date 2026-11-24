# Display

Widgets that present content rather than take input. Except `ProgressIndicator`, which is the
platform's own progress bar or spinner, they are composed in Rust from
[`Container`](layout.md#container), [`Row`](layout.md#row), [`Column`](layout.md#column),
[`Stack`](layout.md#stack), [`Text`](text-and-images.md#text) and
[`Image`](text-and-images.md#image). On Android those become `FrameLayout`s, `TextView`s and
`ImageView`s; on iOS `UIView`s, `UILabel`s and `UIImageView`s. They look the same on both
platforms, and the common modifiers on them style the outermost node. Where one shows or hides
something (`ExpansionTile`, `Stepper`), that state is the application's.

## Card

A rounded, slightly raised surface around related content.

**Android:** `FrameLayout` with a native elevation shadow · **iOS:** `UIView` with a layer shadow

**Create:** `Card::new()` (also `Card::default()`)

| Option | Type | Default | What it does |
|---|---|---|---|
| `child` | `impl Into<Widget<M>>` | none | Appends a child. Children are laid out as in a column. |
| `spacing` | points | `0` | Space between children. |

plus the [common modifiers](modifiers.md). The look is a preset of them: `background(Color::SURFACE)`,
`corner_radius(12)`, `padding(16)`, `elevation(1)`; each can be replaced.

| Event | Payload | When |
|---|---|---|
| `on_tap` | none, sends the given message | The card was tapped. |

```rust,ignore
Card::new()
    .spacing(4)
    .on_tap(Msg::Open(note.id))
    .child(Text::new(&note.title).bold())
    .child(Text::new(&note.summary).color(Color::SECONDARY_TEXT))
```

**Notes:** a card is a [`Container`](layout.md#container) with a look; it is as large as its
children plus the padding, and in a column it is stretched to the column's width. It has no
`menu` or `context_menu`; wrap it in a `Container` for those.

Source: [`rust/src/widgets/card.rs`](../../rust/src/widgets/card.rs) · Showcase page: "Display
pieces"

## ListTile

A row with a title, an optional second line, and room for a widget before and after.

**Android:** composed: a `FrameLayout` with `TextView`s · **iOS:** composed: a `UIView` with a tap
gesture and `UILabel`s

**Create:** `ListTile::new(title)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `subtitle` | `impl Into<String>` | none | A second line under the title, 14 points, in `Color::SECONDARY_TEXT`. |
| `leading` | `impl Into<Widget<M>>` | none | A widget before the title: an icon, an avatar. |
| `trailing` | `impl Into<Widget<M>>` | none | A widget at the end of the row: a switch, a chevron, a value. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_tap` | none, sends the given message | The tile was tapped outside a control in `leading` or `trailing`. |

```rust,ignore
ListTile::new("Wi-Fi")
    .subtitle("Home network")
    .leading(Image::icon(Icon::new().drawable("ic_wifi").sf("wifi")))
    .trailing(Switch::new(self.wifi).on_toggle(Msg::Wifi))
    .on_tap(Msg::OpenWifi)
```

**Notes:** a tile is at least 56 points tall, with 16 points of padding at each side and 8 above
and below; the leading widget, the texts and the trailing widget are 16 points apart and centred
vertically. The texts take the width that is left and wrap. A control in `leading` or `trailing`
keeps its own taps. The title has no styling option; for a styled title, build the row from a
`Container` and a `Row`.

Source: [`rust/src/widgets/list_tile.rs`](../../rust/src/widgets/list_tile.rs) · Showcase page:
"Display pieces"

## Avatar

A circle that shows a person: their picture, or their initials on a color.

**Android:** `ImageView` (picture) or a `FrameLayout` with a `TextView` (initials) · **iOS:**
`UIImageView` (picture) or a `UIView` with a `UILabel` (initials)

**Create:** `Avatar::image(source: ImageSource)`, `Avatar::initials(text)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `radius` | points | `20` | The radius of the circle; the avatar is twice as wide and tall. |
| `color` | `Color` | `Color::TEXT` | The color of the initials. Does nothing on a picture avatar. |

plus the [common modifiers](modifiers.md). The circle's color is `background(Color::OUTLINE)`;
replace it with `background`.

No events. Wrap it in a [`Container`](layout.md#container) with `on_tap` to make it tappable.

```rust,ignore
Avatar::image(ImageSource::url(&user.photo))
Avatar::initials("RW").radius(16)
```

**Notes:** a picture fills the circle and is cropped to it (`ImageScale::Fill`); the outline
color shows while it loads. The initials are bold, 0.4 times the diameter, and centred; they are
sized when the avatar is converted into a `Widget`, from the width `radius` set. Setting `width`
or `height` yourself instead of `radius` leaves the corner radius at 20.

Source: [`rust/src/widgets/avatar.rs`](../../rust/src/widgets/avatar.rs) · Showcase page:
"Display pieces"

## Badge

A small mark on the top right corner of another widget: a count, a short label, or a dot.

**Android:** composed: `FrameLayout`s and a `TextView` over the child · **iOS:** composed:
`UIView`s and a `UILabel` over the child

**Create:** `Badge::new(child)`, with no mark until one of the options below sets one

| Option | Type | Default | What it does |
|---|---|---|---|
| `count` | `usize` | no mark | Shows the number; `0` shows nothing, above `99` shows "99+". |
| `label` | `impl Into<String>` | no mark | Shows a short text. |
| `dot` | `bool` | no mark | Shows an 8 point dot while `true`; `false` removes the mark. |
| `color` | `Color` | red, `0xFFD32F2F` | The color of the mark. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
Badge::new(Image::icon(Icon::new().drawable("ic_inbox").sf("tray")))
    .count(self.unread)
```

**Notes:** `count`, `label` and `dot` all set the one mark, so the last call wins:
`.count(3).dot(false)` shows nothing. A count or label is white bold 11 point text on a pill at
least 16 points wide and 16 tall. The badge is as large as its child, and the mark sits a few
points outside it (6 above, 8 to the right for a label; 2 and 2 for a dot), so leave it room. A
column stretches its children to its width, which would put the mark at the far edge; in a
column, wrap the badge in a [`Row`](layout.md#row). The red is a fixed color: it does not change
in dark mode.

Source: [`rust/src/widgets/badge.rs`](../../rust/src/widgets/badge.rs) · Showcase page: "Display
pieces"

## Divider

A thin line that separates content.

**Android:** `FrameLayout` with a background color · **iOS:** `UIView` with a background color

**Create:** `Divider::new()` (also `Divider::default()`): horizontal, 1 point thick

| Option | Type | Default | What it does |
|---|---|---|---|
| `vertical()` | | horizontal | Makes the line vertical, for a row. The row stretches it to its height. |
| `thickness` | points | `1` | How thick the line is. |
| `indent` | points | `0` | Room before the line starts: on the left of a horizontal line, at the top of a vertical one. |
| `color` | `Color` | `Color::OUTLINE` | The color of the line. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
Column::new()
    .child(Text::new("Inbox"))
    .child(Divider::new().indent(16))
    .child(Text::new("Archive"))
```

**Notes:** call `vertical()` first. `thickness` and `indent` look at the direction the line has
when they are called, so `Divider::new().indent(16).vertical()` leaves a left margin on a vertical
line. For the same reason, a `width` set on a horizontal divider makes those two treat it as
vertical. A horizontal divider takes its length from the column stretching it; in a row, or in a
column with `align_items` other than `Stretch`, give it a `width`.

Source: [`rust/src/widgets/divider.rs`](../../rust/src/widgets/divider.rs) · Showcase page:
"Display pieces"

## ProgressIndicator

The platform's progress bar, or its spinner while the amount is not known.

**Android:** `android.widget.ProgressBar`, horizontal style for a bar, the default circular style
for a spinner · **iOS:** `UIProgressView` for a bar, `UIActivityIndicatorView` (medium) for a
spinner

**Create:** `ProgressIndicator::new(value: f32)` (a bar; the value is clamped to `0.0..=1.0`),
`ProgressIndicator::indeterminate()` (a spinner)

| Option | Type | Default | What it does |
|---|---|---|---|
| `color` | `Color` | `Color::ACCENT` | The color of the filled part of a bar, or of a spinner. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
ProgressIndicator::new(self.downloaded)
ProgressIndicator::indeterminate()
```

**Notes:** a bar fills the width it is given (200 points where nothing bounds it) and is 6 points
tall. A spinner is a 24 point square. On Android the
bar has 1000 steps, so the value is rounded to a thousandth. The track color is the platform's.

Source: [`rust/src/widgets/progress.rs`](../../rust/src/widgets/progress.rs) · Showcase pages:
"Progress", "Spinner"

## ExpansionTile

A header row that shows or hides the content under it.

**Android:** composed: `FrameLayout`s, a `TextView` and an `ImageView` chevron · **iOS:** composed:
`UIView`s (the header with a tap gesture), a `UILabel` and a `UIImageView` chevron

**Create:** `ExpansionTile::new(title)`, closed

| Option | Type | Default | What it does |
|---|---|---|---|
| `subtitle` | `impl Into<String>` | none | A second line under the title, 14 points, in `Color::SECONDARY_TEXT`. |
| `expanded` | `bool` | `false` | Shows the content while `true`. The chevron points up while open, down while closed. |
| `child` | `impl Into<Widget<M>>` | none | Appends a piece of the content. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_toggle` | none, sends the given message | The header was tapped. The application flips its own state. |

```rust,ignore
ExpansionTile::new("Advanced")
    .expanded(self.advanced_open)
    .on_toggle(Msg::ToggleAdvanced)
    .child(Switch::new(self.verbose).on_toggle(Msg::Verbose))
```

**Notes:** the header is at least 56 points tall with 16 points of padding at each side and 12
above and below. The content is a column spaced by 8, with 16 points at each side and 12 below.
It fades in over 150 ms when it opens and is removed at once when it closes. The header's
accessibility label is the title alone, so the subtitle is not announced.

Source: [`rust/src/widgets/expansion_tile.rs`](../../rust/src/widgets/expansion_tile.rs) ·
Showcase page: "Composed inputs"

## Stepper

The numbered steps of a task, top to bottom, with the content of the current one shown.

**Android:** composed: `FrameLayout`s and `TextView`s · **iOS:** composed: `UIView`s (the titles
with a tap gesture) and `UILabel`s

**Create:** `Stepper::new()` (also `Stepper::default()`): no steps, at the first one

| Option | Type | Default | What it does |
|---|---|---|---|
| `step` | title `impl Into<String>`, content `impl Into<Widget<M>>` | none | Appends a step: its title and what it shows while it is current. |
| `current` | `usize` | `0` | Which step is open, counting from zero. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_step` | `usize`, the step's index | A step's title was tapped. |

```rust,ignore
Stepper::new()
    .current(self.step)
    .on_step(Msg::GoTo)
    .step("Address", address_form(self))
    .step("Payment", payment_form(self))
    .step("Confirm", summary(self))
```

**Notes:** each step's number stands in a 24 point circle, in the accent color up to the current
step and in `Color::OUTLINE` after it; steps before the current one show a check mark instead,
and the current title is bold. A vertical [`Divider`](#divider) joins each step to the next. The
open content fades in over 150 ms. There are no next and back buttons: put them in each step's
content. Every step's content is built on every render, though only the current one is shown, so
keep the others cheap. A `current` past the last step shows every step as done and no content.
This is not [`NumberStepper`](inputs.md#numberstepper), the − and + control.

Source: [`rust/src/widgets/stepper.rs`](../../rust/src/widgets/stepper.rs) · Showcase page:
"Composed inputs"
