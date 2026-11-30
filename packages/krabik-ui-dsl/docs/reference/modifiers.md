# Common modifiers

Every widget, including the views of plugins, has the methods on this page, with three
exceptions: [`Tabs`](navigation.md#tabs) and [`List`](layout.md#list) have none of them, and
[`Grid`](layout.md#grid) has only `width`, `height` and `padding`. Size those through their parent. They come from one
macro, `__style_builder!` in [`rust/src/widget.rs`](../../rust/src/widget.rs), so they behave the
same on every widget: they set the node's style, which the Rust layout (Taffy) and both renderers
read. The widget pages list only what is specific to each widget.

```rust,ignore
Text::new("Saved")
    .padding(12)
    .background(Color::SURFACE)
    .corner_radius(8)
    .width_percent(1.0)
    .accessibility_label("Saved message")
    .key("saved")
```

Lengths are logical points (dp on Android, points on iOS). Every length parameter takes
`impl IntoPoints`, so `12`, `12.0` and `12.5_f32` all work.

## Size

| Method | Parameter | What it does |
|---|---|---|
| `width` / `height` | points | A fixed size. |
| `width_percent` / `height_percent` | fraction, `1.0` = all of it | A share of the parent's size. `height_percent` needs a parent whose height is known. |
| `fill_width` / `fill_height` / `fill` | none | All of the parent's width, height, or both: short for `width_percent(1.0)` and `height_percent(1.0)`. |
| `min_width` / `max_width` / `min_height` / `max_height` | points | Bounds on whatever size the node would otherwise get. A long text with `max_width` wraps early. |
| `aspect_ratio` | `f32`, width ÷ height | Derives the missing side from the given one. |
| `grow` | factor | Takes a share of the space left on the parent's main axis (`Spacer` is a node with `grow(1)`). |

A widget given no size takes its natural size: what its text or control measures, or, for
containers, what its children need. Each widget page says what "natural" is for it.

## Spacing

| Method | Parameter | What it does |
|---|---|---|
| `padding` | points | The same space inside every edge. |
| `padding_each` | `EdgeInsets` | Space inside each edge: `EdgeInsets::all`, `EdgeInsets::symmetric(horizontal, vertical)`, or the fields. |
| `margin` / `margin_each` | points / `EdgeInsets` | Space outside the node. |

## Placing children

These matter on nodes that have children (`Column`, `Row`, `Container`, `Card`…); on a leaf
they have no effect.

| Method | Parameter | What it does |
|---|---|---|
| `align_items` | `Align::{Start, Center, End, Stretch}` | Where children sit on the cross axis. |
| `justify_content` | `Justify::{Start, Center, End, SpaceBetween, SpaceAround, SpaceEvenly}` | How children share the main axis. |
| `center` | none | Children in the middle on both axes: short for `align_items(Align::Center)` and `justify_content(Justify::Center)`. |
| `positioned` | `Inset` | Only for a child of a [`Stack`](layout.md#stack): holds the child at distances from the stack's edges (`Inset::new().top(8).right(8)`), on top of the other children and outside the stack's own sizing. |

## Look

| Method | Parameter | What it does |
|---|---|---|
| `background` | `Color` or an ARGB `u32` such as `0xFF15_65C0` | Fills the node. Semantic colors (`Color::SURFACE`, `Color::ACCENT`…) follow light and dark mode; see [tutorial 7](../tutorial/07-colours-and-dark-mode.md). |
| `gradient` | `Gradient::vertical(a, b)` / `Gradient::horizontal(a, b)` | A two-color background. |
| `corner_radius` | points | Rounds all four corners of the background and border, and clips the content. |
| `corner_radii` | `CornerRadii` | A radius per corner. |
| `border` | width, color | A border inside the node's frame. |
| `opacity` | `0.0`…`1.0` | Applies to the node and its children. |
| `elevation` | points | A native shadow (Android's elevation, a layer shadow on iOS). |

## Animation

| Method | What it does |
|---|---|
| `animate(ms)` | Animates later changes of the node's frame and opacity over `ms` milliseconds. `0` makes them snap. |
| `animation(Animation)` / `animation_curve(AnimationCurve)` | The full animation, or just its curve. |
| `animate_enter(ms)` / `animate_exit(ms)` | Fades and scales the node in when it is created, out before it is removed. |
| `enter_curve` / `exit_curve` | The curves of those transitions. |

## Behaviour and identity

| Method | Parameter | What it does |
|---|---|---|
| `enabled` | `bool` | `false` turns interaction off for the node and its children; native controls show their disabled look. |
| `accessibility_label` | text | What TalkBack and VoiceOver announce, and what UI tests find the node by. |
| `tooltip` | text | A small label shown while the node is pressed and held: the platform tooltip on Android, a label above the node on iOS. Meant for icon-only controls; see [Menus](menus.md#tooltips). |
| `key` | `&'static str` or `String` | Identifies the node among its siblings across rebuilds, so a moved row keeps its native view and state. Unique among siblings. |

## Text styling

Widgets that show a text of their own (`Text`, `Button`, `Checkbox`, `RadioButton`,
`RadioGroup`, `TextField`, `DatePicker`, `TabBar`) also have:

| Method | What it does |
|---|---|
| `size(points)` | Font size. |
| `color(Color)` | Text color. |
| `bold()` / `weight(FontWeight)` | Font weight. |

## Not modifiers

Taps are not a common modifier: only the widgets that can be tapped have `on_tap`
([`Container`](layout.md#container), [`Card`](display.md#card), [`Chip`](buttons.md#chip),
[`IconButton`](buttons.md#iconbutton), [`ListTile`](display.md#listtile)); buttons have
`on_click`. Menus that open on a tap or a long press (`menu`, `context_menu`) belong to
`Container`; see [Menus](menus.md#context-menus).

To turn a widget's messages into another type, for a component, use `Widget::map` on the
converted widget (see [tutorial 4](../tutorial/04-components.md)).
