# Navigation

Widgets that switch between views inside one screen: a row of tabs, pages to swipe between, or
both together. In all of them the selected index is the application's state: the widget reports
the index the user picked, and the application passes it back with `selected`. Setting `selected`
never reports back.

Screens, the back stack, the app bar and bottom navigation are not widgets: they belong to the
`Scaffold` and the navigation stack. See tutorial chapter 5,
[Navigation and the scaffold](../tutorial/05-navigation-and-scaffold.md).

## TabBar

A row of tabs that reports the tapped one.

**Android:** `KrabikTabBar`, a horizontal `LinearLayout` of equally wide `TextView`s · **iOS:**
`UISegmentedControl`

**Create:** `TabBar::new(tabs: impl IntoIterator<Item = impl Into<String>>)`, with the first tab
selected

| Option | Type | Default | What it does |
|---|---|---|---|
| `selected` | `usize` | `0` | The index of the selected tab. |
| `size` | points | `14` | Font size of the labels. |
| `color` | `Color` | `Color::TEXT` | Color of the labels. |
| `bold()` / `weight` | `FontWeight` | `Normal` | Weight of the labels. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize`, the tab's index | The user tapped a tab other than the selected one. |

```rust,ignore
TabBar::new(["Day", "Week", "Month"])
    .selected(self.period)
    .on_select(Msg::Period)
```

**Notes:** the bar fills the width it is given (200 points where nothing bounds it) and is 48
points tall. The two platforms look different. On Android the selected tab is drawn bold in
`color` and the others in `color` at 60% opacity, with no indicator line; the weight is only
regular or bold, so any weight from `SemiBold` up is bold. On iOS it is the system segmented
control, which marks the selected segment with its own highlight; the labels take `size`,
`weight` and `color` in both states. A `selected` past the last tab selects the last one.

Source: [`rust/src/widgets/tab_bar.rs`](../../rust/src/widgets/tab_bar.rs),
[`KrabikTabBar.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikTabBar.kt) · Showcase
page: "Tabs"

## Tabs

A [`TabBar`](#tabbar) above content the application builds for the selected tab.

**Android:** composed: a `FrameLayout` holding a `KrabikTabBar` and the content · **iOS:**
composed: a `UIView` holding a `UISegmentedControl` and the content

**Create:** `Tabs::new(tabs: impl IntoIterator<Item = impl Into<String>>)`, with the first tab
selected and no content

| Option | Type | Default | What it does |
|---|---|---|---|
| `selected` | `usize` | `0` | The index of the selected tab. |
| `child` | `impl Into<Widget<M>>` | none | Appends content below the bar. |

No common modifiers: `Tabs` has only the methods above. Wrap it in a
[`Container`](layout.md#container) or a [`Column`](layout.md#column) to size or style it.

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize`, the tab's index | The user tapped a tab other than the selected one. |

```rust,ignore
let content = ["Overview", "Details", "Settings"][self.tab];
Tabs::new(["Overview", "Details", "Settings"])
    .selected(self.tab)
    .on_select(Msg::Tab)
    .child(Text::new(content).padding(16))
```

**Notes:** this is a plain [`Column`](layout.md#column) of a `TabBar` and the children; it has no
native tab controller and does not switch content by itself. Build only the selected tab's
content as the child. It has no text styling for the labels either; use a `TabBar` and your own
column for that.

Source: [`rust/src/widgets/tab_bar.rs`](../../rust/src/widgets/tab_bar.rs) · Showcase page:
"Tabs"

## Pager

Pages side by side; the user swipes from one to the next.

**Android:** `KrabikPager`, a `FrameLayout` that scrolls its pages and snaps to them · **iOS:**
`UIScrollView` with paging enabled

**Create:** `Pager::new()` (also `Pager::default()`): no pages, as wide as its parent

| Option | Type | Default | What it does |
|---|---|---|---|
| `child` | `impl Into<Widget<M>>` | none | Appends one page. |
| `selected` | `usize` | `0` | The page shown. Changing it scrolls there, animated, and the pages keep their state. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize`, the page's index | A swipe settled on a page. Android reports only a page other than the last one reported; iOS reports every settled swipe, even back to the same page. |

```rust,ignore
Pager::new()
    .selected(self.page)
    .on_select(Msg::Page)
    .height(320)
    .child(Text::new("One"))
    .child(Text::new("Two"))
    .child(Text::new("Three"))
```

**Notes:** the pager sets `width_percent(1.0)`. Every page is laid out by Rust exactly as large as
the pager, so the pager needs a height: `height`, or `grow` in a column whose height is known.
The event comes once the scroll has settled, not while the finger moves. Store the index and pass
it back with `selected`, or the next render scrolls back to the old page. A `selected` past the
last page shows the last one. On Android a pager with one page does not scroll; on iOS it does
not bounce.

Source: [`rust/src/widgets/pager.rs`](../../rust/src/widgets/pager.rs),
[`KrabikPager.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikPager.kt) · Showcase
page: "View pager"

## TabsView

A [`TabBar`](#tabbar) above a [`Pager`](#pager), sharing one selection: tapping a tab scrolls to
its page, and swiping a page selects its tab.

**Android:** composed: a `FrameLayout` holding a `KrabikTabBar` and a `KrabikPager` · **iOS:**
composed: a `UIView` holding a `UISegmentedControl` and a paging `UIScrollView`

**Create:** `TabsView::new(tabs: impl IntoIterator<Item = impl Into<String>>)`, with the first tab
selected and no pages

| Option | Type | Default | What it does |
|---|---|---|---|
| `selected` | `usize` | `0` | The selected tab and page. |
| `child` | `impl Into<Widget<M>>` | none | Appends one page. Give one per tab, in the same order. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| `on_select` | `usize`, the index | The user tapped a tab, or a swipe settled on a page. |

```rust,ignore
TabsView::new(["Overview", "Details"])
    .selected(self.tab)
    .on_select(Msg::Tab)
    .height(360)
    .child(Text::new("Overview page"))
    .child(Text::new("Details page"))
```

**Notes:** it fills the width of its parent; the pager grows into the height left under the 48
point bar, so give the tabs view a height. Unlike `Tabs`, every page is built and kept, so a page
keeps its scroll position and state when the user moves away. The tab labels cannot be styled:
`TabsView` has no `size`, `color` or `weight`. Nothing checks that the number of pages matches the
number of tabs.

Source: [`rust/src/widgets/pager.rs`](../../rust/src/widgets/pager.rs) · Showcase page: "Tabs
view"
