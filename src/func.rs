// src/func.rs

pub mod menu {

    use macroquad::prelude::*;

    pub fn list_func(xoff: f32, yoff:f32, scroll: f32, sw: f32, sh: f32) {

        draw_rectangle(xoff, yoff, 2.0, sh-yoff, WHITE);

        draw_rectangle(xoff, yoff, sw-xoff, 2.0, WHITE);
    }
}