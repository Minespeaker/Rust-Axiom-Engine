use macroquad::prelude::*;

#[macroquad::main("Axiom Engine")]

async fn main() {
    loop {
        clear_background(Color::new(0.125,0.125,0.125,1.0));

        draw_rectangle(0.0, 0.0, 100.0, 100.0, WHITE);

        draw_text("Hello, Window!",100.0,40.0,30.0,WHITE);

        next_frame().await;
    }
}