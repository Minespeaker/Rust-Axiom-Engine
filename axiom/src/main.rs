use macroquad::prelude::*;

#[macroquad::main("Axiom Engine")]

// Load the arial font
load_ttf_font("assets/arial.ttf").await.unwrap()

let mud sw = 0
let mud sh = 0

async fn main() {
    loop {
        sw = screen_width()
        sh = screen_height()

        // Define background
        clear_background(Color::new(0.125,0.125,0.125,1.0));

        // Title render
        draw_text("Axiom Engine", )

        next_frame().await;
    }
}