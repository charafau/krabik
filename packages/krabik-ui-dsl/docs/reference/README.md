# Widget reference

One section per widget: what it is, which native view it becomes on Android and on iOS, how to
create it, every option and event, an example, and what differs between the platforms. The
[tutorial](../tutorial/README.md) teaches the widgets in context; this part is for looking one up.

The same text, with every method, is in the API docs: run `cargo doc --open` in your app's `rust/`
directory, or in `rust/` here, and open `krabik_ui_dsl::ui`. Every widget's docs there have an
example that the test suite compiles.

Everything is imported with `use krabik_ui_dsl::ui::*;`. Every widget also has the
[common modifiers](modifiers.md): size, padding, background, corners, animation, `key`,
`accessibility_label`, `tooltip` and the rest.

## Layout

| Widget | What it is |
|---|---|
| [`Column`](layout.md#column) | Children top to bottom. |
| [`Row`](layout.md#row) | Children left to right. |
| [`Container`](layout.md#container) | A box around children that can be tapped, held, or open a menu. |
| [`Stack`](layout.md#stack) | Children on top of each other; `positioned` pins one to the edges. |
| [`Wrap`](layout.md#wrap) | Children in a row that continues on the next line. |
| [`Spacer`](layout.md#spacer) | Empty space that takes what is left. |
| [`ScrollView`](layout.md#scrollview) | Scrolls content larger than the screen. |
| [`List`](layout.md#list) | A long list of rows, recycled if asked, with swipe, drag and sticky headers. |
| [`Grid`](layout.md#grid) | A list with several equal cells on a line. |

## Text and images

| Widget | What it is |
|---|---|
| [`Text`](text-and-images.md#text) | A label, plain or styled. |
| [`Image`](text-and-images.md#image) | A picture from the app, a file, or the network; or an icon. |
| [`Icon`](text-and-images.md#icon) | The icons `Image::icon` and buttons show. |

## Buttons

| Widget | What it is |
|---|---|
| [`Button`](buttons.md#button) | The platform's button: text, filled or outlined. |
| [`IconButton`](buttons.md#iconbutton) | An icon to tap, with an optional label. |
| [`Chip`](buttons.md#chip) | A small rounded label to select, tap or delete. |

## Inputs

| Widget | What it is |
|---|---|
| [`TextField`](inputs.md#textfield) | A field to type text into. |
| [`SearchBar`](inputs.md#searchbar) | A field for a search query. |
| [`Autocomplete`](inputs.md#autocomplete) | A text field that suggests values. |
| [`Switch`](inputs.md#switch) | An on/off switch. |
| [`Checkbox`](inputs.md#checkbox) | A box to tick, with a label. |
| [`RadioButton`](inputs.md#radiobutton) | One choice of several, with a label. |
| [`RadioGroup`](inputs.md#radiogroup) | A list of radio buttons where one is picked. |
| [`Slider`](inputs.md#slider) | A value on a range. |
| [`RangeSlider`](inputs.md#rangeslider) | Two values on a range. |
| [`NumberStepper`](inputs.md#numberstepper) | A number with − and + buttons. |
| [`DatePicker`](inputs.md#datepicker) | A date, a time, or both. |
| [`Dropdown`](inputs.md#dropdown) | One value of a list, picked from a menu. |
| [`SegmentedControl`](inputs.md#segmentedcontrol) | One of a few options, side by side. |

## Menus

| Widget | What it is |
|---|---|
| [`Menu`](menus.md#menu) | The items of a menu, for the widgets below. |
| [`MenuButton`](menus.md#menubutton) | A button that opens a menu. |
| [Context menus](menus.md#context-menus) | A menu on a long press of a `Container`. |
| [Tooltips](menus.md#tooltips) | A label shown while a node is held. |

## Display

| Widget | What it is |
|---|---|
| [`Card`](display.md#card) | A raised surface around related content. |
| [`ListTile`](display.md#listtile) | A row with a title, a subtitle, and something at each end. |
| [`Avatar`](display.md#avatar) | A round picture or initials. |
| [`Badge`](display.md#badge) | A count or a dot on another widget. |
| [`Divider`](display.md#divider) | A thin line between content. |
| [`ProgressIndicator`](display.md#progressindicator) | A bar or spinner. |
| [`ExpansionTile`](display.md#expansiontile) | A row that shows more content when tapped. |
| [`Stepper`](display.md#stepper) | Numbered steps, one open at a time. |

## Navigation

| Widget | What it is |
|---|---|
| [`TabBar`](navigation.md#tabbar) | A row of tabs. |
| [`Tabs`](navigation.md#tabs) | A tab bar above the selected tab's content. |
| [`Pager`](navigation.md#pager) | Pages to swipe between. |
| [`TabsView`](navigation.md#tabsview) | A tab bar above a pager. |

Screens, the app bar, dialogs and sheets are not widgets; see tutorial chapters
[5](../tutorial/05-navigation-and-scaffold.md) and [6](../tutorial/06-dialogs-sheets-and-more-chrome.md).

## Native views

| Widget | What it is |
|---|---|
| [`NativeView`](native-views.md#nativeview) | A view the app's own Kotlin and Swift code makes. |
| [`Rating`](native-views.md#rating) | Stars to tap; the `krabik-rating` plugin. |
| [`WebView`](native-views.md#webview) | A web page; the `krabik-webview` plugin. |
| [`VideoPlayer`](native-views.md#videoplayer) | A video; the `krabik-video` plugin. |

## Keeping it complete

`rust/tests/reference_docs.rs` fails when a widget under `rust/src/widgets/` has no `## Name`
section in these pages, and `#[warn(missing_docs)]` on the widgets module (an error in CI) keeps
every public item documented. [Add a widget](../recipes/add-a-widget.md) lists both steps.
