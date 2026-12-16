use bevy::{asset::RenderAssetUsages, prelude::*};
use burrowkit::{HEIGHT, WIDTH};
use font8x8::UnicodeFonts;
use image::{Rgba, RgbaImage};

pub const NAVY: Rgba<u8> = Rgba([38, 43, 68, 255]);
pub const INK: Rgba<u8> = Rgba([24, 20, 37, 255]);
pub const STEEL: Rgba<u8> = Rgba([58, 68, 102, 255]);
pub const CREAM: Rgba<u8> = Rgba([234, 212, 170, 255]);
pub const GOLD: Rgba<u8> = Rgba([254, 174, 52, 255]);
pub const ORANGE: Rgba<u8> = Rgba([247, 118, 34, 255]);
pub const BLUE: Rgba<u8> = Rgba([44, 232, 245, 255]);

#[derive(Resource)]
pub struct Panel {
    pub base: RgbaImage,
    pub handle: Handle<Image>,
}

pub fn background(title: &str) -> RgbaImage {
    let mut base = RgbaImage::from_pixel(WIDTH.into(), HEIGHT.into(), NAVY);
    let logo = image::load_from_memory(include_bytes!("../../logo.png"))
        .unwrap()
        .into_rgba8();
    image::imageops::overlay(
        &mut base,
        &logo,
        (i64::from(WIDTH) - i64::from(logo.width())) / 2,
        8,
    );
    rect(&mut base, 12, 76, 296, 2, STEEL);
    rect(&mut base, 76, 72, 168, 10, NAVY);
    text(&mut base, 160, 73, title, CREAM);
    base
}

pub fn show(mut commands: Commands, mut images: ResMut<Assets<Image>>, base: RgbaImage) {
    let handle = images.add(Image::from_dynamic(
        base.clone().into(),
        true,
        RenderAssetUsages::default(),
    ));
    commands.spawn(Sprite::from_image(handle.clone()));
    commands.insert_resource(Panel { base, handle });
}

pub fn rect(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, color: Rgba<u8>) {
    for row in y..y + h {
        for col in x..x + w {
            img.put_pixel(col, row, color);
        }
    }
}

pub fn text(img: &mut RgbaImage, center: u32, y: u32, label: &str, color: Rgba<u8>) {
    let x = center - label.len() as u32 * 4;
    for (i, c) in label.chars().enumerate() {
        for (dy, row) in font8x8::BASIC_FONTS.get(c).unwrap().iter().enumerate() {
            for dx in 0..8 {
                if row & (1 << dx) != 0 {
                    img.put_pixel(x + i as u32 * 8 + dx, y + dy as u32, color);
                }
            }
        }
    }
}
