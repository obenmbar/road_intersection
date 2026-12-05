use crate::models::*;
use crate::vehicle::Vehicle;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use std::collections::HashMap;

pub fn draw_scene(
    canvas: &mut Canvas<Window>,
    vehicles: &[Vehicle],
    lights: &HashMap<Direction, LightState>,
) {

    canvas.set_draw_color(Color::RGB(24, 28, 36));
    canvas.clear();

    let start = INTERSECTION_START as i32;
    let end = INTERSECTION_END as i32;
    let win = WINDOW_SIZE as i32;


    canvas.set_draw_color(Color::RGB(44, 62, 80));
    let _ = canvas.fill_rect(Rect::new(start, 0, ROAD_WIDTH as u32, WINDOW_SIZE));
    let _ = canvas.fill_rect(Rect::new(0, start, WINDOW_SIZE, ROAD_WIDTH as u32));


    canvas.set_draw_color(Color::RGB(236, 240, 241));
    let mid = win / 2;
    for pos in (0..win).step_by(30) {
        if pos < start - 10 || pos > end {
            let _ = canvas.fill_rect(Rect::new(mid - 2, pos, 4, 15));
            let _ = canvas.fill_rect(Rect::new(pos, mid - 2, 15, 4));
        }
    }


    let _ = canvas.fill_rect(Rect::new(start, start - 4, LANE_WIDTH as u32, 4)); // North
    let _ = canvas.fill_rect(Rect::new(mid, end, LANE_WIDTH as u32, 4));         // South
    let _ = canvas.fill_rect(Rect::new(end, start, 4, LANE_WIDTH as u32));       // East
    let _ = canvas.fill_rect(Rect::new(start - 4, mid, 4, LANE_WIDTH as u32));   // West

  
    let light_positions = [
        (Direction::North, start - 30, start - 30),
        (Direction::South, end + 10, end + 10),
        (Direction::East, end + 10, start - 30),
        (Direction::West, start - 30, end + 10),
    ];

    for (dir, lx, ly) in light_positions {
        let state = lights.get(&dir).copied().unwrap_or(LightState::Red);
        canvas.set_draw_color(match state {
            LightState::Green => Color::RGB(46, 204, 113),
            LightState::Red => Color::RGB(231, 76, 60),
        });
        let _ = canvas.fill_rect(Rect::new(lx, ly, 20, 20));
    }


    for v in vehicles {
        let (w, h) = v.dimensions();
        let rect = Rect::new(
            (v.x - w as f64 / 2.0) as i32,
            (v.y - h as f64 / 2.0) as i32,
            w,
            h,
        );
        canvas.set_draw_color(v.route.color());
        let _ = canvas.fill_rect(rect);

      
        canvas.set_draw_color(Color::RGB(20, 20, 20));
        let _ = canvas.draw_rect(rect);
    }

    canvas.present();
}