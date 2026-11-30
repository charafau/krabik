# Menus

A menu is a short list of actions or choices that the platform shows on request and closes again.
Rust describes the lines and the message each one sends; Android shows a `PopupMenu` and iOS a
`UIMenu`, anchored to the view that opened it. A menu opens from a [`MenuButton`](#menubutton),
from any container on a tap or a long press (see [Context menus](#context-menus)), or from a
[`Dropdown`](inputs.md#dropdown). This page also covers tooltips, the small explanation shown
when a control is pressed and held.

## Menu

The lines of a popup menu and the message each one sends. It is not a widget by itself; it is
given to a `MenuButton` or to a container.

**Android:** `PopupMenu` · **iOS:** `UIMenu`

**Create:** `Menu::new()`

| Option | Type | Default | What it does |
|---|---|---|---|
| `item(label, message)` | `impl Into<String>`, `M` | none | Appends a line that sends `message`. |
| `item_with_icon(label, icon, message)` | `impl Into<String>`, `Icon`, `M` | none | Appends a line with an icon. |
| `destructive(label, message)` | `impl Into<String>`, `M` | none | Appends a line for an action that removes or destroys something; drawn in red. |

A menu takes no common modifiers; style the button or container that opens it.

| Event | Payload | When |
|---|---|---|
| each line's message | none (a message) | The user picked that line. |

```rust,ignore
Menu::new()
    .item("Rename", Msg::Rename(id))
    .item_with_icon(
        "Share",
        Icon::new().drawable("ic_share").sf("square.and.arrow.up"),
        Msg::Share(id),
    )
    .destructive("Delete", Msg::Delete(id))
```

**Notes:** the lines appear in the order they were added. An icon is an Android drawable name or
an SF Symbol name; Android shows menu icons only from Android 10. A menu with no lines opens
nothing. If the application replaces the menu while it is open, a pick of a line the new menu no
longer has is dropped.

Source: [`rust/src/widgets/menu.rs`](../../rust/src/widgets/menu.rs),
[`KrabikMenus.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikMenus.kt),
[`rust/src/ios/widgets/container.rs`](../../rust/src/ios/widgets/container.rs) · Showcase page:
"Menus & choices"

## MenuButton

A button that opens a menu when tapped.

**Android:** composed; the menu is a `PopupMenu` · **iOS:** composed; the menu is a `UIMenu`
opened by a clear `UIButton` laid over the container

**Create:** `MenuButton::new(label: impl Into<String>, menu: Menu<M>)` for a text with a small
down arrow; `MenuButton::icon(icon: Icon, label: impl Into<String>, menu: Menu<M>)` for an icon
only, where `label` is what a screen reader announces.

| Option | Type | Default | What it does |
|---|---|---|---|
| `tint` | `impl Into<Color>` | `Color::TEXT` | Color of the text and the icons. |

plus the [common modifiers](modifiers.md).

| Event | Payload | When |
|---|---|---|
| the menu's messages | none (a message) | The user picked a line; see [Menu](#menu). |

```rust,ignore
MenuButton::new(
    "Sort",
    Menu::new().item("By name", Msg::ByName).item("By date", Msg::ByDate),
)

MenuButton::icon(Icon::more(), "More actions", Menu::new().item("Archive", Msg::Archive))
```

**Notes:** a `Container` with a menu, holding a `Text` and an arrow `Image`, or only the icon. The
text form is as wide as its content plus 12 points on each side and at least 44 points tall,
with 8 point corners; the icon form is at least 44 points square and round. It has no background
of its own; add one with `.background(..)`.

Source: [`rust/src/widgets/menu.rs`](../../rust/src/widgets/menu.rs) · Showcase page: "Menus &
choices"

## Context menus

Any `Container` can open a menu itself:

- `.menu(menu)` opens it on a tap, anchored to the container. The container then reports no tap
  of its own.
- `.context_menu(menu)` opens it when the container is pressed and held. The container then
  reports no long press of its own, but its `on_tap` still works.

```rust,ignore
Container::new()
    .padding(16)
    .on_tap(Msg::Open(id))
    .context_menu(
        Menu::new()
            .item("Rename", Msg::Rename(id))
            .destructive("Delete", Msg::Delete(id)),
    )
    .child(Text::new(&note.title))
```

On Android both are a `PopupMenu` anchored to the container. On iOS a tap menu is a `UIMenu` on a
clear `UIButton` laid over the container, and a context menu is the system's
`UIContextMenuInteraction`, which lifts the container while the menu is open. Both methods are on
`Container` only; to give another widget a menu, wrap it in a container. An empty menu is the
same as none.

Source: [`rust/src/widgets/menu.rs`](../../rust/src/widgets/menu.rs) · Showcase page: "Menus &
choices"

## Tooltips

`.tooltip(text)` is a common modifier available on every widget. It explains the widget in a
small label that appears while the widget is pressed and held.

```rust,ignore
IconButton::new(Icon::search(), "Find notes")
    .on_tap(Msg::Find)
    .tooltip("Search every note")
```

On Android it is the platform's tooltip (`TooltipCompat.setTooltipText`), which also appears on
mouse hover. On iOS, where UIKit shows tooltips only for a pointer, a long press shows a label
above the widget for about two seconds. Use it for controls whose meaning is not written on them,
icon buttons above all. The widget should not also react to a long press of its own.

Source: [`rust/src/widget.rs`](../../rust/src/widget.rs),
[`rust/src/ios/tooltip.rs`](../../rust/src/ios/tooltip.rs) · Showcase page: "Menus & choices"
