use crate::models::*;
use crate::vehicle::Vehicle;
use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::render::Canvas;
use sdl2::video::Window;
use std::collections::HashMap;

pub fn draw_scene(
    canvas: &mut Canvas<Window>,
    vehicles: &[Vehicle],
    lights: &HashMap<Direction, LightState>,
) {

    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();

    let start = INTERSECTION_START as i32; // 340
    let end = INTERSECTION_END as i32;     // 460
    let mid = WINDOW_SIZE as i32 / 2;      // 400
    let win = WINDOW_SIZE as i32;          // 800

  
    canvas.set_draw_color(Color::RGB(200, 200, 200));
    for pos in [start, mid, end] {
        let _ = canvas.draw_line(Point::new(pos, 0), Point::new(pos, start));
        let _ = canvas.draw_line(Point::new(pos, end), Point::new(pos, win));
        let _ = canvas.draw_line(Point::new(0, pos), Point::new(start, pos));
        let _ = canvas.draw_line(Point::new(end, pos), Point::new(win, pos));
    }

  
    let light_positions = [
        (Direction::North, start - 35, start - 35), 
        (Direction::South, end + 5,    end + 5),    
        (Direction::East,  end + 5,    start - 35), 
        (Direction::West,  start - 35, end + 5),    
    ];

    for (dir, lx, ly) in light_positions {
        let color = match lights[&dir] {
            LightState::Green => Color::RGB(0, 220, 0),
            LightState::Red   => Color::RGB(220, 0, 0),
        };
        canvas.set_draw_color(color);
        let _ = canvas.draw_rect(Rect::new(lx, ly, 30, 30));
    }

    
    for v in vehicles {
        let (w, h) = v.dimensions();
        canvas.set_draw_color(v.route.color());
        let _ = canvas.fill_rect(Rect::new(
            (v.x - w as f64 / 2.0) as i32,
            (v.y - h as f64 / 2.0) as i32,
            w,
            h,
        ));
    }

    canvas.present();
}