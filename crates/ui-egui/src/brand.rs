//! Approved VectorStrike artwork shared by the native window, app bar, and About dialog.

use std::sync::{Arc, OnceLock};

use craft::ui::contract::MemoProps;
use craft::ui::primitives::{Glyph, Revision, TextureStore, TextureStoreOptions};
use craft::ui::style::UiTokens;
use egui::{Color32, ColorImage, Painter, Pos2, Rect, Vec2};

const SIZE: usize = 128;

/// The key a `Picture` stores the brand mark's texture under.
pub(crate) const BRAND_KEY: u64 = 0x5653_4252_414e_4421;

/// The store that holds the VectorStrike mark's scaled texture for each pixel size it is drawn at.
const STRIKE_MARK_STORE: &str = "vectorstrike-brand-mark";

/// Approved handoff artwork, resized as one full canvas without cropping or extra padding.
pub fn icon_rgba() -> Vec<u8> {
    include_bytes!("../../../assets/branding/VectorStrike-128.rgba").to_vec()
}

fn decode() -> ColorImage {
    ColorImage::from_rgba_unmultiplied([SIZE, SIZE], &icon_rgba())
}

/// The brand mark's image, decoded on first use.
pub(crate) fn image() -> Arc<ColorImage> {
    static IMAGE: OnceLock<Arc<ColorImage>> = OnceLock::new();
    IMAGE.get_or_init(|| Arc::new(decode())).clone()
}

/// The square `image` scaled to `side` pixels a side, each pixel a weighted average of the area around it.
fn scaled(image: &ColorImage, side: u32) -> ColorImage {
    let [w, h] = image.size;
    let Some(source) = image::RgbaImage::from_raw(w as u32, h as u32, image.as_raw().to_vec()) else { return image.clone() };
    // The pixels are premultiplied, so the transparent ground does not darken the edges.
    let small = image::imageops::resize(&source, side, side, image::imageops::FilterType::Triangle);
    ColorImage::from_rgba_premultiplied([side as usize, side as usize], &small)
}

/// The approved VectorStrike mark as the icon of a button on the title bar.
#[derive(MemoProps)]
pub(crate) struct StrikeMark;

/// The mark the title bar's button shows.
pub(crate) static STRIKE_MARK: StrikeMark = StrikeMark;

impl Glyph for StrikeMark {
    fn paint(&self, painter: &Painter, _tokens: &UiTokens, rect: Rect, _color: Color32, _mirrored: bool) {
        let per_point = painter.pixels_per_point();
        let side = (rect.width().min(rect.height()) * per_point).round().max(1.0);
        let corner = (rect.center() * per_point - Vec2::splat(side / 2.0)).round();
        let place = Rect::from_min_size(Pos2::new(corner.x / per_point, corner.y / per_point), Vec2::splat(side / per_point));
        let store = TextureStore::<u32>::in_context(painter.ctx(), STRIKE_MARK_STORE, TextureStoreOptions::default());
        let texture = store.get_or_put(painter.ctx(), side as u32, Revision::default(), || scaled(&image(), side as u32));
        painter.image(texture.id, place, texture.uv(), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_decodes_to_a_rounded_128_px_tile() {
        let img = image();
        assert_eq!(img.size, [128, 128]);
        // Preserve the approved full-canvas derivative, including its 254-alpha center.
        assert_eq!(img.pixels[0].a(), 0);
        assert_eq!(img.pixels[64 * 128 + 64].a(), 254);
    }

    #[test]
    fn the_scaled_strike_mark_keeps_clear_corners_and_opaque_body() {
        let small = scaled(&image(), 40);
        assert_eq!(small.size, [40, 40]);
        assert_eq!(small.pixels[0].a(), 0, "the corner is clear");
        assert!(small.pixels.iter().any(|p| p.a() >= 250), "the mark has solid pixels");
    }
}
