use macroquad::prelude::*;

#[macroquad::main("Axiom Engine")]

async fn main() {
    let mut sw = 0.0;
    let mut sh = 0.0;
    let arial = load_ttf_font("assets/Arial.ttf").await.unwrap();

    loop {
        sw = screen_width();
        sh = screen_height();

        // Define background
        clear_background(Color::new(0.125,0.125,0.125,1.0));

        // Title render
        draw_text_ex("Axiom Engine", (sw/2.0)-(measure_text("Axiom Engine",Some(&arial),32,1.0)/2),32.0,TextParams {
                                                            font: Some(&arial),
                                                            font_size: 32,
                                                            color: WHITE,
                                                            ..Default::default()
                                                            });

        next_frame().await;
    }
}