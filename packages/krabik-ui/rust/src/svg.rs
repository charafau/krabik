//! SVG images, rendered in Rust so both platforms show the same pixels.
//!
//! The platforms hand over the bytes of an `.svg` asset and get back its
//! natural size or a PNG of it at the size it is shown at. A PNG is what
//! both `BitmapFactory` and `UIImage` take without further conversion.
//!
//! Everything static SVG has is supported, filters such as `feGaussianBlur`
//! included. Text is not: there are no fonts here to draw it with.

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

use crate::geometry::Size;
use crate::ui::ImageScale;

/// The largest side a rendering may have, in pixels. A request beyond it is
/// almost certainly a layout that has not settled.
const MAX_SIDE: u32 = 4096;

/// Whether an asset is an SVG, going by its name.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(crate) fn is_svg(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("svg"))
}

/// The size the document asks for, in logical points.
pub(crate) fn natural_size(data: &[u8]) -> Option<Size> {
    let size = Tree::from_data(data, &Options::default()).ok()?.size();
    Some(Size::new(size.width(), size.height()))
}

/// Renders the document into `width` by `height` pixels and encodes the
/// result as a PNG.
///
/// The drawing is placed as `scale` says, centred: fitted, filled and
/// cropped, stretched, at its natural size, or fitted but never enlarged.
/// `density` is how many pixels one point is, which gives the natural size
/// in pixels.
pub(crate) fn render_png(
    data: &[u8],
    width: u32,
    height: u32,
    scale: ImageScale,
    density: f32,
) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return None;
    }
    let tree = Tree::from_data(data, &Options::default()).ok()?;
    let size = tree.size();
    let (across, down) = (width as f32 / size.width(), height as f32 / size.height());
    let natural = density.max(f32::MIN_POSITIVE);
    let (x, y) = match scale {
        ImageScale::Fit => (across.min(down), across.min(down)),
        ImageScale::Fill => (across.max(down), across.max(down)),
        ImageScale::Stretch => (across, down),
        ImageScale::Center => (natural, natural),
        ImageScale::ScaleDown => {
            let factor = across.min(down).min(natural);
            (factor, factor)
        }
    };
    let transform = Transform::from_scale(x, y).post_translate(
        (width as f32 - size.width() * x) / 2.0,
        (height as f32 - size.height() * y) / 2.0,
    );

    let mut pixmap = Pixmap::new(width, height)?;
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.encode_png().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A red square on the left half of a 40 by 20 drawing.
    const HALF_RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"
        viewBox="0 0 40 20"><rect width="20" height="20" fill="#ff0000"/></svg>"##;

    fn pixels(png: &[u8]) -> Pixmap {
        Pixmap::decode_png(png).expect("a png")
    }

    fn alpha(pixmap: &Pixmap, x: u32, y: u32) -> u8 {
        pixmap.pixel(x, y).expect("inside").alpha()
    }

    #[test]
    fn an_svg_is_known_by_its_name() {
        assert!(is_svg("logo.svg"));
        assert!(is_svg("art/Hero.SVG"));
        assert!(!is_svg("logo.png"));
        assert!(!is_svg("svg"));
    }

    #[test]
    fn the_natural_size_is_the_documents() {
        assert_eq!(
            natural_size(HALF_RED.as_bytes()),
            Some(Size::new(40.0, 20.0))
        );
        assert_eq!(natural_size(b"not an svg"), None);
    }

    #[test]
    fn a_drawing_fits_inside_the_pixels_it_is_given() {
        // Twice as large, in a square: letterboxed above and below.
        let png = render_png(HALF_RED.as_bytes(), 80, 80, ImageScale::Fit, 1.0).expect("rendered");
        let pixmap = pixels(&png);
        assert_eq!((pixmap.width(), pixmap.height()), (80, 80));
        assert_eq!(alpha(&pixmap, 10, 5), 0, "above the drawing");
        assert_eq!(alpha(&pixmap, 10, 40), 255, "the red half");
        assert_eq!(alpha(&pixmap, 70, 40), 0, "the empty half");
    }

    #[test]
    fn a_filling_drawing_covers_the_pixels_and_is_cropped() {
        // Scaled to the height of the square, so only the middle shows.
        let png = render_png(HALF_RED.as_bytes(), 80, 80, ImageScale::Fill, 1.0).expect("rendered");
        let pixmap = pixels(&png);
        assert_eq!(alpha(&pixmap, 10, 5), 255, "red reaches the top");
        assert_eq!(alpha(&pixmap, 70, 75), 0, "the empty half is on the right");
    }

    #[test]
    fn a_stretched_drawing_loses_its_aspect_ratio() {
        // 40 by 20 into a square: the red half becomes the whole left half.
        let png =
            render_png(HALF_RED.as_bytes(), 80, 80, ImageScale::Stretch, 1.0).expect("rendered");
        let pixmap = pixels(&png);
        assert_eq!(alpha(&pixmap, 10, 2), 255, "red reaches the top");
        assert_eq!(alpha(&pixmap, 10, 77), 255, "and the bottom");
        assert_eq!(alpha(&pixmap, 70, 40), 0, "the right half is empty");
    }

    #[test]
    fn a_centred_drawing_keeps_its_natural_size() {
        // 40 by 20 points at two pixels a point is 80 by 40, centred in 120 by 120.
        let png =
            render_png(HALF_RED.as_bytes(), 120, 120, ImageScale::Center, 2.0).expect("rendered");
        let pixmap = pixels(&png);
        assert_eq!(alpha(&pixmap, 21, 60), 255, "the red half starts at 20");
        assert_eq!(alpha(&pixmap, 18, 60), 0, "nothing left of it");
        assert_eq!(alpha(&pixmap, 30, 38), 0, "nothing above 40");
        assert_eq!(alpha(&pixmap, 30, 42), 255, "red from 40 down");
    }

    #[test]
    fn scaling_down_never_enlarges() {
        // Room for four times the drawing: it stays at its natural size.
        let small = render_png(HALF_RED.as_bytes(), 160, 160, ImageScale::ScaleDown, 1.0)
            .expect("rendered");
        let natural =
            render_png(HALF_RED.as_bytes(), 160, 160, ImageScale::Center, 1.0).expect("rendered");
        assert_eq!(small, natural);
        // Less room than the drawing: it fits, like `Fit`.
        let tight =
            render_png(HALF_RED.as_bytes(), 20, 20, ImageScale::ScaleDown, 1.0).expect("rendered");
        let fit = render_png(HALF_RED.as_bytes(), 20, 20, ImageScale::Fit, 1.0).expect("rendered");
        assert_eq!(tight, fit);
    }

    #[test]
    fn a_blur_filter_is_rendered() {
        let blurred = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40">
            <filter id="b" x="-50%" y="-50%" width="200%" height="200%">
                <feGaussianBlur stdDeviation="4"/>
            </filter>
            <rect x="10" y="10" width="20" height="20" fill="#0000ff" filter="url(#b)"/>
        </svg>"##;
        let pixmap = pixels(
            &render_png(blurred.as_bytes(), 40, 40, ImageScale::Fit, 1.0).expect("rendered"),
        );
        // Just outside the square there is colour that the blur spread.
        let edge = alpha(&pixmap, 7, 20);
        assert!(edge > 0 && edge < 255, "alpha {edge}");
    }

    #[test]
    fn nothing_is_rendered_for_an_empty_or_absurd_size() {
        assert!(render_png(HALF_RED.as_bytes(), 0, 10, ImageScale::Fit, 1.0).is_none());
        assert!(render_png(HALF_RED.as_bytes(), MAX_SIDE + 1, 10, ImageScale::Fit, 1.0).is_none());
        assert!(render_png(b"not an svg", 10, 10, ImageScale::Fit, 1.0).is_none());
    }
}
