use macroquad::prelude::*;

const FIELD_SIZE: f32 = 60.;
const COLUMN_COUNT: i32 = 10;
const ROW_COUNT: i32 = 8;

struct Field {
    x: f32,
    y: f32,
    id: i32,
}

impl Field {
    pub fn new(x: f32, y: f32, id: i32) -> Self {
        Self { x, y, id }
    }
}

fn draw_field(x: f32, y: f32, id: i32) {
    draw_rectangle(x, y, FIELD_SIZE, FIELD_SIZE, GRAY);
    // TODO: remove later, for test only
    draw_text(&id.to_string(), x + 2., y + 16., 18., BLACK);
}

fn draw_fields(fields: &Vec<Field>) {
    for field in fields {
        draw_field(field.x * FIELD_SIZE, field.y * FIELD_SIZE, field.id);
    }
}

fn draw_grid_lines() {
    let grid_width = COLUMN_COUNT as f32 * FIELD_SIZE;
    let grid_height = ROW_COUNT as f32 * FIELD_SIZE;

    for col in 0..=COLUMN_COUNT {
        let x = col as f32 * FIELD_SIZE;
        draw_line(x, 0., x, grid_height, 2.0, BLACK);
    }

    for row in 0..=ROW_COUNT {
        let y = row as f32 * FIELD_SIZE;
        draw_line(0., y, grid_width, y, 2.0, BLACK);
    }
}

#[macroquad::main("MoleGame")]
async fn main() {
    let mut game_fields: Vec<Field> = Vec::new();

    for col in 0..COLUMN_COUNT {
        for row in 0..ROW_COUNT {
            let id = col + row * COLUMN_COUNT;
            game_fields.push(Field::new(col as f32, row as f32, id));
        }
    }

    loop {
        clear_background(WHITE);

        draw_fields(&game_fields);
        draw_grid_lines();

        next_frame().await
    }
}
