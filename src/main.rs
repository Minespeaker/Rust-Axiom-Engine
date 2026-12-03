// src/main.rs

use macroquad::prelude::*;
mod func;
use func::*;

// Window config

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Rustion Engine".to_owned(),
        platform: miniquad::conf::Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]

async fn main() {
    let mut sw = screen_width();
    let mut sh = screen_height();

    println!("scrnX {}", sw);
    println!("scrny {}", sh);

    let arial = load_ttf_font("assets/Arial.ttf").await.unwrap();

    loop {

        // Define background
        clear_background(Color::new(0.125,0.125,0.125,1.0));

        // Title render
        draw_text_ex("Rustion Engine", (sw/2.0)-(measure_text("Rustion Engine",Some(&arial),32,1.0).width/2.0),25.0,TextParams {
                                                            font: Some(&arial),
                                                            font_size: 32,
                                                            color: WHITE,
                                                            ..Default::default()
                                                            });

        draw_rectangle(0.0, 35.0, sw, 2.0, WHITE);

        list_func(35.0, 70.0, 0.0, sw, sh, arial.clone());

        next_frame().await;

        sw = screen_width();
        sh = screen_height();
   }
}