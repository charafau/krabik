# Text and images

Text is drawn and measured by the platform: Rust asks Android or iOS how large a string is at
a given width and lays it out from that. Images are native image views; bundled files load at
once, remote ones in the background. Icons are images the platform has by name, drawn in one
color.

## Text

A run of text: a label, a heading, a paragraph, plain or in parts with their own style.

**Android:** `TextView` · **iOS:** `UILabel` inside a `UIView`

**Create:** `Text::new(content: impl Into<String>)` or `Text::rich(spans: impl IntoIterator<Item = Span>)`

| Option | Type | Default | What it does |
|---|---|---|---|
| `size` | points | `16` | Font size. |
| `color` | `Color` or ARGB `u32` | `Color::TEXT` | Text color. |
| `bold` | — | not bold | Sets the weight to `FontWeight::Bold`. |
| `weight` | `FontWeight` | `FontWeight::Normal` | Font weight, `Thin` to `Black`; the font's nearest weight is used. |
| `italic` | — | off | Draws the text in italics. |
| `underline` | — | off | Draws a line under the text. |
| `strikethrough` | — | off | Draws a line through the text. |
| `font` | `Font` | `Font::System` | A font file bundled with the app: `Font::asset("fonts/Inter.ttf")`. |
| `text_align` | `TextAlign` | `TextAlign::Start` | `Start`, `Center` or `End` inside the text's frame. |
| `max_lines` | `u32` | unlimited | At most this many lines; `0` counts as `1`. |
| `ellipsis` | — | off | Ends the last visible line with "…" when the text does not fit. |
| `letter_spacing` | points | `0` | Extra space between characters; negative tightens. |
| `line_height` | points | the font's own | Height of one line; `0` or less means the font's own. |
| `selectable` | — | off | Lets the user copy the text. |

plus the [common modifiers](modifiers.md).

A `Span` (for `Text::rich`) has `Span::new(text)` and `size`, `color`, `bold`, `weight`,
`italic`, `underline`, `strikethrough` and `font`. What a span does not set comes from the
text. A `&str` or `String` converts into a plain span with `.into()`.

No events.

```rust,ignore
Text::new("Settings").size(22).bold()

Text::new("Changes are saved as you make them.")
    .size(14)
    .color(Color::SECONDARY_TEXT)
    .max_lines(2)
    .ellipsis()

Text::rich([
    Span::new("By continuing you accept the "),
    Span::new("terms").bold().underline(),
    Span::new("."),
])
```

**Notes:**

- A text is as large as the platform measures it at the width it is given. A long text wraps;
  in a row it may shrink to the width its siblings leave and wrap there, instead of pushing
  them out. `max_width` makes it wrap earlier.
- `selectable`: on Android the user can select any part of the text; on iOS a long press offers
  "Copy" for the whole text. Changing `selectable` creates a new native view.
- `text_align`: on Android `Start` and `End` follow the layout direction; on iOS they are
  always left and right.
- Without `ellipsis` a text cut off by `max_lines` simply ends at the last line.
- Empty spans are dropped from a rich text. Span offsets are counted in UTF-16, which the
  framework does for you; emoji and accented letters are safe.
- A tap on a text does nothing; put it in a [`Container`](layout.md#container) with `on_tap`.

Source: [`rust/src/widgets/text.rs`](../../rust/src/widgets/text.rs) · Showcase page: "Text"

## Image

A picture: a file bundled with the app, an image from a URL, or an icon.

**Android:** `ImageView` (loaded with Coil) · **iOS:** `UIImageView`

**Create:** `Image::new(source: ImageSource)` with `ImageSource::asset(path)` or
`ImageSource::url(url)`; or `Image::icon(icon: Icon)`, see [Icon](#icon)

| Option | Type | Default | What it does |
|---|---|---|---|
| `scale` | `ImageScale` | `ImageScale::Fit` | How the image fills its frame, always centred: `Fit` shows all of it, enlarged if small; `Fill` covers the frame and crops; `Stretch` fills the frame exactly and loses the aspect ratio; `Center` keeps the natural size and crops; `ScaleDown` fits but never enlarges. |
| `tint` | `Color` or ARGB `u32` | none; `Color::TEXT` for an icon | The one color an icon is drawn in. Other images ignore it. |
| `size` | points | none; `24` for an icon | Sets the width and the height to the same value. |

plus the [common modifiers](modifiers.md).

No events.

```rust,ignore
Image::new(ImageSource::asset("logo.webp"))
    .width(96)
    .accessibility_label("Logo")

Image::new(ImageSource::url("https://example.com/photo.jpg"))
    .width_percent(1.0)
    .aspect_ratio(2.0)
    .scale(ImageScale::Fill)
    .corner_radius(16)
```

**Notes:**

- **Where files come from.** Android: the app's `assets` folder (`file:///android_asset/…`).
  iOS: a file at the root of the app bundle, not the asset catalog.
- **Size.** A bundled image takes its natural size, scaled down to the width it is given; with
  only a width or only a height, the other side follows the image's aspect ratio. A remote
  image has no size until it is given one: set a width and a height, or a width (or
  `width_percent`) and an `aspect_ratio`. Otherwise it is zero by zero and never shows.
- **Natural size differs between platforms for bitmaps.** Android divides the file's pixels by
  the screen density; iOS takes the pixels as points. A 300-pixel-wide file is 100 points wide
  on a 3× Android phone and 300 on an iPhone. Give bitmap images a width.
- **SVG.** An `.svg` asset is drawn in Rust at the size it is shown, so it stays sharp. It
  needs the crate's `svg` feature in the app's `Cargo.toml`; without it Android logs an error
  and shows nothing. Its natural size is the size the file declares, in points, on both
  platforms. Only bundled SVGs are drawn this way; a remote `.svg` goes to the ordinary image
  loader.
- **Remote images.** Android uses Coil, with its caches and a cross-fade. iOS downloads with
  `NSURLSession` and keeps each image in memory for the rest of the session, with no fade; a
  failed download is tried again on a later render.
- With `ImageScale::Fill` or `Center` both platforms clip the image to its frame. `corner_radius` rounds it.
- `Center` and `ScaleDown` depend on the natural size, so they inherit the platform difference in how a bundled bitmap's pixels become points (see above). An SVG's natural size is the same on both.
- An image that means something should have an `accessibility_label`.

Source: [`rust/src/widgets/image.rs`](../../rust/src/widgets/image.rs),
[`KrabikImages.kt`](../../shared/android/src/main/java/dev/krabik/ui/KrabikImages.kt),
[`rust/src/ios/images.rs`](../../rust/src/ios/images.rs) · Showcase page: "Image"

## Icon

The name of an icon on each platform; `Image::icon` shows it, and buttons, chips, menus and
the bottom navigation take one.

**Android:** a drawable resource in an `ImageView` · **iOS:** an SF Symbol, or an asset-catalog
image drawn as a template, in a `UIImageView`

**Create:** `Icon::new()`, then the names; or one of the built-in icons below. Shown with
`Image::icon(icon)`.

| Option | Type | Default | What it does |
|---|---|---|---|
| `drawable` | `impl Into<String>` | none | The Android drawable resource name, e.g. `"ic_home"`. |
| `sf` | `impl Into<String>` | none | The iOS SF Symbol or asset-catalog name, e.g. `"house.fill"`. |
| `shared` | `impl Into<String>` | none | A name used on a platform that has no name of its own above. |

Built in, on both platforms:

| Icon | Android drawable | SF Symbol |
|---|---|---|
| `Icon::add()` | `krabik_ic_add` | `plus` |
| `Icon::remove()` | `krabik_ic_remove` | `minus` |
| `Icon::close()` | `krabik_ic_close` | `xmark` |
| `Icon::check()` | `krabik_ic_check` | `checkmark` |
| `Icon::search()` | `krabik_ic_search` | `magnifyingglass` |
| `Icon::chevron_down()` | `krabik_ic_chevron_down` | `chevron.down` |
| `Icon::chevron_up()` | `krabik_ic_chevron_up` | `chevron.up` |
| `Icon::chevron_right()` | `krabik_ic_chevron_right` | `chevron.right` |
| `Icon::more()` | `krabik_ic_more` | `ellipsis` |

No events.

```rust,ignore
Image::icon(Icon::new().drawable("ic_home").sf("house.fill")).tint(Color::ACCENT)

Image::icon(Icon::close()).size(16)
```

**Notes:** an icon image is 24 points square and drawn in `Color::TEXT` unless `size` and
`tint` say otherwise. A name the platform does not have shows nothing and is logged once
(`no drawable named …` on Android, `no symbol or image named …` on iOS). An icon that stands
alone should say what it means with `accessibility_label`. Android drawables are resources of
the app (`res/drawable`), not files in `assets`.

Source: [`rust/src/style.rs`](../../rust/src/style.rs) (`Icon`),
[`rust/src/widgets/image.rs`](../../rust/src/widgets/image.rs) (`Image::icon`) · Showcase page:
"Wrap & position" (Icons)
