// src/func.rs

use macroquad::prelude::*;
use std::fs;
use std::io;
use std::path::Path;

pub fn list_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<String>> {
    fs::read_dir(path)?
        .map(|entry| {
            let entry = entry?;
            let mut name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type()?.is_dir() {
                name.push('/');
            }
            Ok(name)
        })
        .collect()
}

pub fn list_file_size(path: &str) -> io::Result<Vec<u64>> {
    fs::read_dir(path)?
        .map(|entry| {
            let metadata = entry?.metadata()?;
            Ok(metadata.len())
        })
        .collect()
}

pub fn list_func(xoff: f32, yoff:f32, scroll: f32, sw: f32, sh: f32, font: Font) {

    draw_rectangle(xoff,yoff,2.0,sh-yoff,WHITE);

    draw_rectangle(xoff,yoff,sw-xoff,2.0,WHITE);

    let mut count = 0.0;
    for i in list_file("projects").unwrap_or_default() {
        draw_rectangle(xoff+3.0,yoff+(count*60.0)+4.0,sw-435.0,50.0,GRAY);
        draw_text_ex(i, xoff+3.0,yoff+(count*60.0)+18.0,TextParams {
                                                            font: Some(&font),
                                                            font_size: 16,
                                                            color: WHITE,
                                                            ..Default::default()
                                                            });
        count += 1.0;
    }
}