# Layout

These widgets place other widgets. The layout is computed in Rust (flexbox and grid, with
Taffy) and the platforms only receive frames, so a layout looks the same on Android and iOS.
`Column`, `Row`, `Stack`, `Wrap` and `Spacer` are layout nodes: they have no native view
unless they paint something (a background, a gradient, corners, a border, an opacity below
one, an elevation) or carry something only a view can (an `accessibility_label`, a `tooltip`,
an animation). Then they get a plain view: a `FrameLayout` on Android (a `View` for a spacer)
and a `UIView` on iOS. `Container`, `ScrollView` and `List` always have a native view.

## Column

Lays its children out top to bottom.

**Android:** none, or a `FrameLayout` when it paints · **iOS:** none, or a `UIView` when it paints

**Create:** `Column::new()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `spacing` | points | `0` | Space between two children. |
| `child` | `impl Into<Widget<M>>` | none | Appends a child. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
Column::new()
    .spacing(12)
    .padding(16)
    .child(Text::new("Sign in").size(22).bold())
    .child(Text::new("Use the account you made on the website."))
```

**Notes:** a column is as tall as its children and the spacing between them, and as wide as
its widest child. Its children stretch to its width (`align_items` is `Align::Stretch` by
default) and are packed at the top (`justify_content` is `Justify::Start`). A child with
`grow` or a [`Spacer`](#spacer) takes the height that is left, which only exists when the
column has more height than its children need: a fixed `height`, a `height_percent`, or a
`grow` of its own in a parent that has one.

Source: [`rust/src/widgets/containers.rs`](../../rust/src/widgets/containers.rs) · Showcase page: "Layouts"

## Row

Lays its children out left to right, on one line.

**Android:** none, or a `FrameLayout` when it paints · **iOS:** none, or a `UIView` when it paints

**Create:** `Row::new()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `spacing` | points | `0` | Space between two children. |
| `child` | `impl Into<Widget<M>>` | none | Appends a child. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
Row::new()
    .spacing(8)
    .align_items(Align::Center)
    .child(Text::new("Total"))
    .child(Spacer::new())
    .child(Text::new("12.50").bold())
```

**Notes:** a row is as wide as its children and the spacing between them, and as tall as its
tallest child; the children stretch to its height unless `align_items` says otherwise. A text
in a row may shrink to the width its siblings leave and wrap there. The children never move
to a second line; use [`Wrap`](#wrap) for that.

Source: [`rust/src/widgets/containers.rs`](../../rust/src/widgets/containers.rs) · Showcase page: "Layouts"

## Container

A box around its content that can be tapped, held, dragged, pinched, or open a menu.

**Android:** `FrameLayout` with a click and a long-click listener, and a touch listener
(`KrabikGestures`) for double taps, drags and pinches · **iOS:** `UIView` with a
`UITapGestureRecognizer` and a `UILongPressGestureRecognizer`, and tap (two taps), pan, pinch
and rotation recognizers made when first needed

**Create:** `Container::new()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `child` | `impl Into<Widget<M>>` | none | Appends a child. |
| `menu` | `Menu<M>` | none | Opens the menu on a tap, anchored to the container. See [Menus](menus.md#context-menus). |
| `context_menu` | `Menu<M>` | none | Opens the menu on a long press. See [Menus](menus.md#context-menus). |
| `drag_axis` | `Axis` | any | Lets a drag start only along this direction; a scroll view around keeps the other. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_tap` | none (`M`) | The container was tapped somewhere no control inside it took the tap. |
| `on_long_press` | none (`M`) | The container was pressed and held. |
| `on_double_tap` | none (`M`) | The container was tapped twice in quick succession. |
| `on_drag` | `Drag` (`fn(Drag) -> M`) | Every step of a one-finger drag: start, moves, end or cancel. |
| `on_pinch` | `Pinch` (`fn(Pinch) -> M`) | Every step of a two-finger pinch: scale and rotation. |

A `Drag` carries its `phase` (`GesturePhase::Start`, `Update`, `End`, `Cancel`), `dx` and `dy`
(points moved on the screen since the start) and `velocity_x`/`velocity_y` (points per second,
set at `End`). A `Pinch` carries its `phase`, `scale` (1.0 at the start) and `rotation` (radians
since the start, clockwise). Each step holds the whole gesture so far: keep the value you had
at `Start` and apply the step to it.

```rust,ignore
Container::new()
    .padding(16)
    .background(Color::SURFACE)
    .corner_radius(12)
    .on_tap(Msg::Open(note.id))
    .child(Row::new().child(Text::new(&note.title)).child(Spacer::new()))
```

**Notes:** unlike a [`Column`](#column) a container always has a native view, which is why it
is the widget for a tappable card or list row. More than one child are laid out as in a
column; the container is as large as its children need. It only reacts to touches while it
has a handler or a menu. A `menu` replaces the container's own `on_tap`, and a `context_menu`
its `on_long_press`. On iOS a context menu is the system's, which lifts the container while it
is open. A [`Button`](buttons.md#button) or other control inside keeps its own taps.

A drag without `drag_axis` owns every touch that starts on the container, so a scroll view
around it does not scroll from there; with an axis, the scroll view keeps the other direction.
A drag or pinch that starts cancels the container's tap and long press. With `on_double_tap`,
`on_tap` is sent only once it is clear that no second tap follows. Distances are measured on
the screen, so an application can move the container under the finger (with `positioned` or a
margin) without the numbers jumping. Nothing rotates or scales a view by itself: the
application changes the size or position it describes. Showcase page: "Gestures".

Source: [`rust/src/widgets/containers.rs`](../../rust/src/widgets/containers.rs),
[`rust/src/widgets/menu.rs`](../../rust/src/widgets/menu.rs) · Showcase page: "Container"

## Stack

Lays its children on top of each other, the first at the back.

**Android:** none, or a `FrameLayout` when it paints · **iOS:** none, or a `UIView` when it paints

**Create:** `Stack::new()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `child` | `impl Into<Widget<M>>` | none | Adds a child above the ones added before. |

plus the [common modifiers](modifiers.md). On a child of the stack,
[`positioned(Inset)`](modifiers.md#placing-children) holds it at distances from the stack's
edges.

No events.

```rust,ignore
Stack::new()
    .child(Avatar::initials("RW"))
    .child(
        Container::new()
            .width(10)
            .height(10)
            .corner_radius(5)
            .background(0xFF2E_7D32)
            .positioned(Inset::new().top(0).right(0)),
    )
```

**Notes:** the stack is a grid of one cell. It is as large as its largest child unless it is
given a size. Every child fills it by default; `align_items(Align::Center)` (or `Start`,
`End`) keeps the children at their own size and places them on both axes. A positioned child
does not count for the stack's size. `Inset` sides that are not set do not hold the child, and
two opposite sides stretch it between them unless it has a size of its own. `positioned` on a
child of anything other than a stack is ignored.

Source: [`rust/src/widgets/containers.rs`](../../rust/src/widgets/containers.rs) · Showcase
pages: "Stack", "Wrap & position"

## Wrap

A row that continues on a new line when its children do not fit.

**Android:** none, or a `FrameLayout` when it paints · **iOS:** none, or a `UIView` when it paints

**Create:** `Wrap::new()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `spacing` | points | `0` | Space between two children on a line, and between lines unless `run_spacing` is set. |
| `run_spacing` | points | the `spacing` | Space between two lines. |
| `child` | `impl Into<Widget<M>>` | none | Appends a child. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
Wrap::new()
    .spacing(8)
    .run_spacing(8)
    .child(Chip::new("Rust"))
    .child(Chip::new("Kotlin"))
    .child(Chip::new("Swift"))
```

**Notes:** it needs a width to wrap at, which it has wherever a column stretches it (or with
`width_percent(1.0)`). Each line is as tall as its tallest child. Unlike a `Row`, its
`align_items` is `Align::Start` by default, so a child keeps its own height and sits at the top
of its line.

Source: [`rust/src/widgets/containers.rs`](../../rust/src/widgets/containers.rs) · Showcase
page: "Wrap & position"

## Spacer

Empty space that takes the room left on its parent's main axis.

**Android:** none, or a `View` when it paints · **iOS:** none, or a `UIView` when it paints

**Create:** `Spacer::new()`

No options of its own; it has the [common modifiers](modifiers.md).

No events.

```rust,ignore
Row::new()
    .child(Text::new("Inbox").bold())
    .child(Spacer::new())
    .child(Text::new("3 unread"))
```

**Notes:** a spacer is a node with `grow(1)`, so two spacers share the space left equally. It
is zero long when nothing is left: in a column that is only as tall as its children, or in a
[`ScrollView`](#scrollview), whose content has no height to share. A spacer with a `height`
still grows when there is room; add `.grow(0)` for a fixed gap, or use the parent's `spacing`.

Source: [`rust/src/widgets/containers.rs`](../../rust/src/widgets/containers.rs) · Showcase page: "Layouts"

## ScrollView

Scrolls content that may be larger than the space it is given.

**Android:** `ScrollView` / `HorizontalScrollView`, in a `SwipeRefreshLayout` with `on_refresh`
· **iOS:** `UIScrollView`, with a `UIRefreshControl` for `on_refresh`

**Create:** `ScrollView::new()` (vertical) or `ScrollView::horizontal()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `child` | `impl Into<Widget<M>>` | none | Appends a child. |
| `refreshing` | `bool` | `false` | Shows the pull-to-refresh indicator while true. |

plus the [common modifiers](modifiers.md). `axis()` reads back whether it is
`Axis::Vertical` or `Axis::Horizontal`.

| Event | Payload | When |
|---|---|---|
| `on_refresh` | none (`M`) | The user pulled the content down past its top. Vertical scroll views only. |

```rust,ignore
let mut rows = Column::new().spacing(8);
for index in 1..=20 {
    rows = rows.child(Text::new(format!("Row {index}")));
}
ScrollView::new()
    .width_percent(1.0)
    .height(220)
    .child(rows)
```

**Notes:** without a size a scroll view is as large as its content, and nothing scrolls. Give
it a bounded size: `grow(1)` in a column that has a height, a fixed height, or a percentage of
a parent whose size is known. Its children are laid out like a column's (a row's when
horizontal), keep their whole length along the scroll axis, and stretch across it unless
`align_items` says otherwise. Both platforms clip the content; Android fades the edge where
content continues, iOS bounces. A horizontal scroll view ignores `on_refresh`. Whether
pull-to-refresh is on is part of the view's identity, so adding or removing `on_refresh`
creates a new native view. The application decides how long the indicator shows: set
`refreshing(true)` when the refresh starts and `false` when the data arrives. For many similar
rows use a [`List`](#list), which builds only the visible ones.

Source: [`rust/src/widgets/scroll.rs`](../../rust/src/widgets/scroll.rs) · Showcase pages:
"Scroll view", "Pull to refresh"

## List

A virtualized vertical list: only the rows near the viewport exist.

**Android:** `ScrollView` (windowed) or `RecyclerView` (recycled) · **iOS:** `UIScrollView`
(windowed) or `UICollectionView` (recycled); with `on_refresh`, `SwipeRefreshLayout` and
`UIRefreshControl`

**Create:** `List::new(items: impl Into<Arc<Vec<T>>>)`, then `key` and `row`, which are
required

| Option | Type | Default | What it does |
|---|---|---|---|
| `key` | `Fn(&T) -> String` | required | The stable key of an item, unique in the list. |
| `row` | `Fn(&T) -> Widget<M>` | required | Builds the row of an item; called only for visible items. |
| `item_height` | points | none (rows are measured) | Fixes every row to this height. |
| `estimated_height` | points | `56` | The height assumed for a row that has not been measured yet. |
| `buffer` | `usize` | `3` | Extra rows built above and below the viewport. |
| `revision` | `u64` | none | A number that changes whenever the items, their order or their keys change; lets a measured list skip re-keying every item. |
| `recycled` | — | windowed | Uses the platform's recycler. |
| `row_transition` | milliseconds | `0` (none) | Cross-fades a recycled row when its holder is bound to new content. |
| `sticky_header` | `Fn(&T) -> bool` | none | Keeps the items it picks at the top while their section scrolls. Recycled lists only. |
| `refreshing` | `bool` | `false` | Shows the pull-to-refresh indicator while true. |

`List` has **no** common modifiers; see the notes.

| Event | Payload | When |
|---|---|---|
| `on_refresh` | none (`M`) | The user pulled the list down past its top. |
| `on_dismiss` | `Fn(&T) -> M`, the item | The user swiped a row away. Recycled lists only. |
| `on_reorder` | `Fn(usize, usize) -> M`, from and to index | The user dropped a row, dragged after a long press, at another place. Recycled lists only. |

```rust,ignore
Column::new()
    .height(400)
    .child(
        List::new(contacts.clone())
            .item_height(48)
            .key(|contact| contact.id.to_string())
            .row(|contact| {
                Container::new()
                    .padding(12)
                    .on_tap(Msg::Open(contact.id))
                    .child(Text::new(&contact.name))
                    .into()
            }),
    )
```

**Notes:**

- The list is as wide as its parent and grows into the height its parent leaves. It has no
  `width`, `height`, `padding` or other modifiers, so size it by its parent: a column with a
  height, or one that grows in a screen.
- Pass an `Arc<Vec<T>>` (cloning the `Arc`) so a rebuild does not copy the items.
- Converting a list without `key` or `row` into a `Widget` panics. Two items with the same key
  share a native view; the framework logs this once.
- Windowed (the default): the rows are ordinary views inside a scroll view, placed at their
  position in the full content, with empty space above and below. Without `item_height` each
  row is measured and cached; without `revision` the whole list is re-keyed on every build,
  which is fine for hundreds of rows, not for many thousands.
- Recycled: the platform owns scrolling and reuses row views. `item_height` is optional. A new
  render rebinds the visible rows, so state changes reach them. `on_dismiss`, `on_reorder`,
  `sticky_header` and `row_transition` only work here; a windowed list ignores them. On a
  desktop host (tests) a recycled list is windowed.
- The list is the application's state: a swiped or dragged row goes back unless `update`
  removes or moves the item (`let item = items.remove(from); items.insert(to, item);`).
  Reordering works best with an `item_height`. A pinned sticky header is a picture of the row
  and does not react to touches.
- Adding or removing `on_refresh` creates a new native view.

Source: [`rust/src/widgets/list.rs`](../../rust/src/widgets/list.rs) · Showcase pages:
"Windowed list", "Recycled list", "List gestures", "Pull to refresh"

## Grid

A scrolling list with a fixed number of equally wide cells on every line.

**Android:** as [`List`](#list): `ScrollView`, or `RecyclerView` when recycled · **iOS:**
`UIScrollView`, or `UICollectionView` when recycled

**Create:** `Grid::new(items: impl Into<Arc<Vec<T>>>)`, then `key` and `cell`, which are
required

| Option | Type | Default | What it does |
|---|---|---|---|
| `key` | `Fn(&T) -> String` | required | The stable key of an item, unique in the grid. |
| `cell` | `Fn(&T) -> Widget<M>` | required | Builds the widget of an item; called only for visible items. |
| `columns` | `usize` | `2` | Items on a line; at least one. |
| `spacing` | points | `0` | Space between cells, across and down. |
| `cell_height` | points | none (lines are measured) | Fixes the height of every cell. |
| `recycled` | — | windowed | Uses the platform's recycler, as `List::recycled`. |
| `revision` | `u64` | none | As `List::revision`. |
| `width` | points | the parent's width | A fixed width. |
| `height` | points | grows into its parent | A fixed height; stops the grid growing. |
| `padding` | points | `0` | Space around the whole grid. |

`Grid` has only the three style methods above, not the full common modifiers.

No events.

```rust,ignore
Grid::new(photos.clone())
    .columns(3)
    .spacing(4)
    .key(|photo| photo.id.to_string())
    .cell(|photo| {
        Image::new(ImageSource::url(&photo.thumb))
            .aspect_ratio(1.0)
            .scale(ImageScale::Fill)
            .into()
    })
```

**Notes:** a grid is built from other widgets: each line is a row of a `List`, a `Row` of
equally wide `Column`s that each hold one cell. Everything in the [`List`](#list) notes
holds; it needs a bounded height, and a line is as tall as its tallest cell unless
`cell_height` is set. A last line that is not full keeps its cells at the same width as the
others. The grid has no events of its own: put `on_tap` on a [`Container`](#container) in
the cell. Converting a grid without `key` or `cell` into a `Widget` panics.

Source: [`rust/src/widgets/grid.rs`](../../rust/src/widgets/grid.rs) · Showcase page: "Grid"
