use raylib::prelude::*;

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 800;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .title("Chess Game")
        .build();

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        //     create_board(&mut d);
    }
}

// fn create_board(d: &mut RaylibDrawHandle) {
//     for i in 0..10 {
//         for j in 0..10 {
//             if i % 2 == 0 && j % 2 != 0 {
//                 d.draw_rectangle(100 * i, 100 * j, 100, 100, Color::BLACK);
//             }
//
//             if i % 2 != 0 && j % 2 == 0 {
//                 d.draw_rectangle(100 * i, 100 * j, 100, 100, Color::BLACK);
//             }
//         }
//     }
// }
