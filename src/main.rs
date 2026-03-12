use macroquad::prelude::*;

#[macroquad::main("MoleGame")]
async fn main() {
    loop {
        clear_background(WHITE);

        next_frame().await
    }
}
