# Buttons

Widgets the user taps to start something. `Button` is the platform's own button. `IconButton` and
`Chip` are composed in Rust from a tappable [`Container`](layout.md#container), an
[`Image`](text-and-images.md#image) icon and a [`Text`](text-and-images.md#text), so they look the
same on both platforms. None of them keeps state: a tap sends a message, and the application
decides what changes.

## Button

The platform's button with a text label.

**Android:** `android.widget.Button`, with the capitals, minimum size and insets removed ·
**iOS:** `UIButton` of the system type

**Create:** `Button::new(label)` (plain), `Button::filled(label)` (white text on the accent color,
rounded ends: the main action of a screen), `Button::outlined(label)` (accent text in a rounded
outline: an action next to a filled one)

| Option | Type | Default | What it does |
|---|---|---|---|
| `font` | `Font` | `Font::System` | The label's font; `Font::asset("fonts/Inter-Medium.ttf")` names a file bundled with the app. |
| `size` | points | `16` | Font size of the label. |
| `color` | `Color` | `Color::TEXT` (`filled`: white, `outlined`: `Color::ACCENT`) | Label color. |
| `bold()` / `weight` | `FontWeight` | `Normal` (`filled`/`outlined`: `Medium`) | Label weight. |

plus the [common modifiers](modifiers.md). `filled` also sets `background(Color::ACCENT)` and
`corner_radius(22)`; `outlined` sets `border(1, Color::OUTLINE)` and `corner_radius(22)`. Any later
style call replaces what the look set.

| Event | Payload | When |
|---|---|---|
| `on_click` | none, sends the given message | The button was pressed and released. |

```rust,ignore
Row::new()
    .spacing(8)
    .child(Button::outlined("Cancel").on_click(Msg::Cancel))
    .child(Button::filled("Save").on_click(Msg::Save))
```

**Notes:** the natural size is the label plus 16 points at each side and 12 above and below, with
the label at least 20 high, so a default button is 44 points tall. The padding is reserved by the
Rust layout, not by the native view, so both platforms measure the same. `enabled(false)` shows the
native disabled look. On iOS the system button dims its title while pressed; on Android the
pressed look is the theme's.

Source: [`rust/src/widgets/button.rs`](../../rust/src/widgets/button.rs) · Showcase page:
"Button"; the `filled` and `outlined` looks are on "Display pieces"

## IconButton

An icon to tap, alone or before a short text.

**Android:** composed: a `FrameLayout` with an `ImageView` (and a `TextView`) · **iOS:** composed:
a `UIView` with a tap gesture, a `UIImageView` (and a `UILabel`)

**Create:** `IconButton::new(icon: Icon, label)`. The label is what a screen reader announces and
what UI tests find the button by; it is not shown.

| Option | Type | Default | What it does |
|---|---|---|---|
| `icon_size` | points | `24` | The side of the icon. |
| `tint` | `Color` | `Color::TEXT` | Color of the icon and of the text. |
| `text` | `impl Into<String>` | none | Shows a text after the icon, 8 points from it, and adds 12 points of padding at each side. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_tap` | none, sends the given message | The button was tapped. |

```rust,ignore
IconButton::new(
    Icon::new().drawable("ic_share").sf("square.and.arrow.up"),
    "Share",
)
.on_tap(Msg::Share)
```

**Notes:** the button is at least 44 by 44 points, with the icon centred, and its corners are
rounded by 22, so a `background` set on an icon-only button is a circle. It has no `size`, `color` or `bold` text
styling; `tint` colors the text, which keeps the default font size. `accessibility_label`
replaces the label given to `new`. Icons name an Android drawable and an SF Symbol; see
[`Icon`](text-and-images.md#icon).

Source: [`rust/src/widgets/icon_button.rs`](../../rust/src/widgets/icon_button.rs) · Showcase
pages: "Display pieces", "Menus & choices"

## Chip

A compact, rounded label: a filter to switch on, a tag to remove, a suggestion to tap.

**Android:** composed: a `FrameLayout` with an `ImageView` and a `TextView` · **iOS:** composed: a
`UIView` with a tap gesture, a `UIImageView` and a `UILabel`

**Create:** `Chip::new(label)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `icon` | `Icon` | none | Shows a 16 point icon before the label. |
| `selected` | `bool` | `false` | Shows the chip as picked: a light accent fill and a check mark in place of the icon. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_tap` | none, sends the given message | The chip was tapped. |
| `on_delete` | none, sends the given message | The remove (×) button after the label was tapped. Setting it is what shows that button. |

```rust,ignore
Wrap::new()
    .spacing(8)
    .run_spacing(8)
    .child(Chip::new("Rust").selected(self.rust).on_tap(Msg::ToggleRust))
    .child(Chip::new("draft").on_delete(Msg::RemoveTag(3)))
```

**Notes:** a chip is 32 points tall, with 12 points of padding at each side, and as wide as its
content; the label is 14 points. An unselected chip has a 1 point `Color::OUTLINE` border. Setting
your own `background` or `border` turns off both the selected fill and the outline, so the
selected state then only shows as the check mark. The state is the application's: `on_tap` does
not flip `selected`. The remove button is announced as "Remove" followed by the label. Several
chips in a [`Wrap`](layout.md#wrap) offer a choice of many.

Source: [`rust/src/widgets/chip.rs`](../../rust/src/widgets/chip.rs) · Showcase pages: "Wrap &
position" (filter chips), "Display pieces" (tags)
