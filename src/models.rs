use sdl2::pixels::Color;

pub const WINDOW_SIZE: u32 = 800;
pub const ROAD_WIDTH: i32 = 120;
pub const LANE_WIDTH: i32 = 60;
pub const INTERSECTION_START: f64 = 340.0; 
pub const INTERSECTION_END: f64 = 460.0;   

pub const VEHICLE_LEN: f64 = 40.0;
pub const VEHICLE_WIDTH: f64 = 30.0;
pub const SAFETY_GAP: f64 = 20.0;
pub const SPEED: f64 = 3.0;


pub const LANE_LENGTH: f64 = INTERSECTION_START;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    North, 
    South, 
    East,  
    West,  
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Straight,
    Left,
    Right,
}

impl Route {
    pub fn color(&self) -> Color {
        match self {
            Route::Straight => Color::RGB(52, 152, 219), 
            Route::Left => Color::RGB(241, 196, 15),     
            Route::Right => Color::RGB(230, 126, 34),  
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightState {
    Red,
    Green,
}