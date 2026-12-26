use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Cursor;

use ab_glyph::{Font, FontRef, Glyph, PxScale, ScaleFont, point};
use image::imageops::{self, FilterType};
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::prelude::*;
use laravel::{cache, task};

use crate::models::Post;

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 630;

/// The line the site's own link preview leads with.
pub const SITE_HEADLINE: &str = "Say what you really think.";

/// Bump to redraw every cached image after changing the design.
const VERSION: u32 = 1;

const PADDING: i32 = 80;
const FOOTER_HEIGHT: i32 = 64;
const TEXT_BOTTOM_GAP: i32 = 48;
const FOOTER_TEXT_SIZE: f32 = 30.0;
const LINE_HEIGHT: f32 = 1.45;

/// Font sizes to try for the headline, largest first, until the text fits.
const HEADLINE_SIZES: [f32; 6] = [76.0, 68.0, 60.0, 54.0, 48.0, 42.0];

const PAPER: Rgba<u8> = Rgba([255, 255, 255, 255]);
const INK: [u8; 3] = [0x17, 0x17, 0x17];
const MUTED_INK: [u8; 3] = [0x52, 0x52, 0x52];

const HEADLINE_FONT: &[u8] = include_bytes!("../../resources/fonts/og/RobotoSlab-Bold.ttf");
const FOOTER_FONT: &[u8] = include_bytes!("../../resources/fonts/og/Inter-Medium.ttf");
const LOGO: &[u8] = include_bytes!("../../resources/images/og-logo.png");

/// The PNG shown when a story is shared, drawn once per headline.
pub async fn for_story(post: &Post) -> laravel::Result<Vec<u8>> {
    drawn_once(&post.id.to_string(), headline(&post.title, post.share_quote.as_deref())).await
}

/// The PNG for pages that have none of their own, like the home page.
pub async fn for_site() -> laravel::Result<Vec<u8>> {
    drawn_once("site", SITE_HEADLINE.to_owned()).await
}

/// Changes whenever a story's image does, so that other sites fetch the new one.
pub fn version_of(post: &Post) -> String {
    fingerprint(&[&post.title, post.share_quote.as_deref().unwrap_or_default()])[..8].to_owned()
}

/// The text the image leads with: the share quote in curly quotes, or the title.
pub fn headline(title: &str, share_quote: Option<&str>) -> String {
    let quote = share_quote.unwrap_or_default().squish();

    if quote.is_empty() {
        title.squish()
    } else {
        format!("“{}”", quote.trim_matches(['"', '“', '”']))
    }
}

/// The site's address without its scheme, e.g. "honestthoughts.com".
pub fn site_address(app_url: &str) -> &str {
    let address = app_url.split_once("://").map_or(app_url, |(_, rest)| rest);
    let host = address.split(['/', ':', '?', '#']).next().unwrap_or(address);

    host.strip_prefix("www.").unwrap_or(host)
}

async fn drawn_once(subject: &str, headline: String) -> laravel::Result<Vec<u8>> {
    let address = site_address(&laravel::config().app.url.to_string()).to_owned();
    let key = format!("share-image:{subject}:{}", fingerprint(&[&address, &headline]));

    cache::remember(&key, 30.days(), async || {
        task::spawn_blocking(move || draw(&headline, &address)).await?
    })
    .await
}

fn fingerprint(parts: &[&str]) -> String {
    let mut hasher = DefaultHasher::new();
    (VERSION, parts).hash(&mut hasher);

    format!("{:016x}", hasher.finish())
}

/// Sets the headline large on a white card, with the logo and address in the lower right corner.
pub fn draw(headline: &str, address: &str) -> laravel::Result<Vec<u8>> {
    let mut canvas = RgbaImage::from_pixel(WIDTH, HEIGHT, PAPER);
    draw_headline(&mut canvas, headline)?;
    draw_footer(&mut canvas, address)?;

    let mut png = Cursor::new(Vec::new());
    canvas.write_to(&mut png, ImageFormat::Png)?;

    Ok(png.into_inner())
}

fn draw_headline(canvas: &mut RgbaImage, headline: &str) -> laravel::Result<()> {
    let font = FontRef::try_from_slice(HEADLINE_FONT)?;
    let max_width = (WIDTH as i32 - PADDING * 2) as f32;
    let max_height = HEIGHT as i32 - PADDING * 2 - FOOTER_HEIGHT - TEXT_BOTTOM_GAP;

    let mut typeface = Typeface::new(&font, HEADLINE_SIZES[0]);
    let mut lines = typeface.wrap(headline, max_width);

    for size in &HEADLINE_SIZES[1..] {
        if typeface.block_height(lines.len()) <= max_height {
            break;
        }
        typeface = Typeface::new(&font, *size);
        lines = typeface.wrap(headline, max_width);
    }

    // Drop words from the end until even the smallest size fits...
    let mut words: Vec<_> = headline.split(' ').collect();
    while words.len() > 1 && typeface.block_height(lines.len()) > max_height {
        words.pop();
        let kept = words.join(" ");
        let shortened = format!("{}…", kept.trim_end_matches([' ', ',', '.', ';', ':', '—', '-']));
        lines = typeface.wrap(&shortened, max_width);
    }

    let top = PADDING + ((max_height - typeface.block_height(lines.len())) / 2).max(0);
    let mut baseline = top + typeface.cap_height();

    for line in &lines {
        typeface.draw(canvas, line, PADDING as f32, baseline as f32, INK);
        baseline += typeface.leading();
    }

    Ok(())
}

fn draw_footer(canvas: &mut RgbaImage, address: &str) -> laravel::Result<()> {
    let logo_left = WIDTH as i32 - PADDING - FOOTER_HEIGHT;
    let footer_top = HEIGHT as i32 - PADDING - FOOTER_HEIGHT;
    let logo = image::load_from_memory_with_format(LOGO, ImageFormat::Png)?.to_rgba8();
    let logo = imageops::resize(&logo, FOOTER_HEIGHT as u32, FOOTER_HEIGHT as u32, FilterType::Lanczos3);
    imageops::overlay(canvas, &logo, logo_left.into(), footer_top.into());

    let font = FontRef::try_from_slice(FOOTER_FONT)?;
    let typeface = Typeface::new(&font, FOOTER_TEXT_SIZE);
    let left = (logo_left - 20) as f32 - typeface.width(address);
    let baseline = footer_top + (FOOTER_HEIGHT + typeface.cap_height()) / 2;
    typeface.draw(canvas, address, left, baseline as f32, MUTED_INK);

    Ok(())
}

/// A font at one size, measured the way the PHP app's image library does.
struct Typeface<'a> {
    font: &'a FontRef<'a>,
    scale: PxScale,
}

impl<'a> Typeface<'a> {
    fn new(font: &'a FontRef<'a>, size: f32) -> Self {
        // PHP turns pixels into points with a factor of 0.76, and draws at 96 dots per inch...
        let em = size * 0.76 * 96.0 / 72.0;
        let units_per_em = font.units_per_em().unwrap_or(1000.0);

        Self {
            font,
            scale: PxScale::from(em * font.height_unscaled() / units_per_em),
        }
    }

    /// The text's glyphs, each placed after the one before it, and the total width.
    fn lay_out(&self, text: &str) -> (Vec<Glyph>, f32) {
        let font = self.font.as_scaled(self.scale);
        let mut glyphs = Vec::new();
        let mut x = 0.0;
        let mut previous = None;

        for character in text.chars() {
            let id = font.glyph_id(character);
            if let Some(previous) = previous {
                x += font.kern(previous, id);
            }
            glyphs.push(id.with_scale_and_position(self.scale, point(x, 0.0)));
            x += font.h_advance(id);
            previous = Some(id);
        }

        (glyphs, x)
    }

    fn width(&self, text: &str) -> f32 {
        self.lay_out(text).1
    }

    /// The distance from the top of the tallest letter to the bottom of the lowest.
    fn ink_height(&self, text: &str) -> i32 {
        let bounds: Vec<_> = self
            .lay_out(text)
            .0
            .into_iter()
            .filter_map(|glyph| self.font.outline_glyph(glyph))
            .map(|outline| outline.px_bounds())
            .collect();
        let top = bounds.iter().map(|it| it.min.y).fold(0.0, f32::min);
        let bottom = bounds.iter().map(|it| it.max.y).fold(0.0, f32::max);

        (bottom - top).round() as i32
    }

    fn cap_height(&self) -> i32 {
        self.ink_height("T")
    }

    /// The distance between baselines.
    fn leading(&self) -> i32 {
        ((self.ink_height("Hy") as f32 * LINE_HEIGHT).round() * 0.8).round() as i32
    }

    fn block_height(&self, lines: usize) -> i32 {
        self.leading() * (lines as i32 - 1) + self.cap_height()
    }

    fn wrap(&self, text: &str, max_width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();

        for word in text.split(' ') {
            let longer = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };

            if line.is_empty() || self.width(&longer) <= max_width {
                line = longer;
            } else {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            }
        }
        lines.push(line);

        lines
    }

    fn draw(&self, canvas: &mut RgbaImage, text: &str, left: f32, baseline: f32, ink: [u8; 3]) {
        for mut glyph in self.lay_out(text).0 {
            glyph.position.x += left;
            glyph.position.y += baseline;
            let Some(outline) = self.font.outline_glyph(glyph) else {
                continue;
            };
            let corner = outline.px_bounds().min;

            outline.draw(|x, y, coverage| {
                let (x, y) = (x as i32 + corner.x as i32, y as i32 + corner.y as i32);
                let pixel = u32::try_from(x)
                    .ok()
                    .zip(u32::try_from(y).ok())
                    .and_then(|(x, y)| canvas.get_pixel_mut_checked(x, y));

                if let Some(pixel) = pixel {
                    for (channel, ink) in pixel.0.iter_mut().zip(ink) {
                        let paper = f32::from(*channel);
                        *channel = (paper + (f32::from(ink) - paper) * coverage.min(1.0)).round() as u8;
                    }
                }
            });
        }
    }
}
