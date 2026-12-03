// src/func.rs

use macroquad::prelude::*;
use std::fs;
use std::io;
use std::path::Path;

pub fn list_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<String>> {
    fs::read_dir(path)?
        .map(|entry| {
            entry.map(|e| e.file_name().to_string_lossy().into_owned())
        })
        .collect()
}

pub fn list_func(xoff: f32, yoff:f32, scroll: f32, sw: f32, sh: f32, font: Font) {

    draw_rectangle(xoff,yoff,2.0,sh-yoff,WHITE);

    draw_rectangle(xoff,yoff,sw-xoff,2.0,WHITE);

    let mut count = 0.0;
    for i in list_file("projects").unwrap_or_default() {
        draw_rectangle(xoff+3.0,yoff+(count*60.0)+4.0,sw-70.0,50.0,GRAY);
        draw_text_ex(i, xoff+3.0,yoff+(count*60.0)+18.0,TextParams {
                                                            font: Some(&font),
                                                            font_size: 16,
                                                            color: WHITE,
                                                            ..Default::default()
                                                            });
        count += 1.0;
    }
}