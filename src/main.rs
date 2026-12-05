mod models;
mod render;
mod traffic;
mod vehicle;

use models::*;
use rand::Rng;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::collections::HashMap;
use std::time::Duration;
use traffic::TrafficController;
use vehicle::{update_vehicles, Vehicle};

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("Road Intersection Simulation", WINDOW_SIZE, WINDOW_SIZE)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .accelerated()
        .build()
        .map_err(|e| e.to_string())?;

    let mut event_pump = sdl_context.event_pump()?;
    let mut vehicles: Vec<Vehicle> = Vec::new();
    let mut controller = TrafficController::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(key), ..
                } => {
                    let spawn_dir = match key {
                        Keycode::Up => Some(Direction::South),    
                        Keycode::Down => Some(Direction::North), 
                        Keycode::Right => Some(Direction::West),  
                        Keycode::Left => Some(Direction::East),   
                        Keycode::R => {
                            let idx = rand::thread_rng().gen_range(0..4);
                            Some(Direction::ALL[idx])
                        }
                        _ => None,
                    };

                    if let Some(dir) = spawn_dir {
                        if let Some(v) = Vehicle::try_spawn(&vehicles, dir) {
                            vehicles.push(v);
                        }
                    }
                }
                _ => {}
            }
        }

       
        let mut queues: HashMap<Direction, usize> = HashMap::new();
        for dir in Direction::ALL {
            queues.insert(dir, 0);
        }
        for v in &vehicles {
            if v.is_before_stop_line() {
                *queues.entry(v.origin).or_insert(0) += 1;
            }
        }

        let intersection_busy = vehicles.iter().any(|v| v.is_inside_intersection());

        controller.update(&queues, intersection_busy);
        update_vehicles(&mut vehicles, &controller.lights);
        render::draw_scene(&mut canvas, &vehicles, &controller.lights);

        std::thread::sleep(Duration::from_millis(16)); 
    }

    Ok(())
}