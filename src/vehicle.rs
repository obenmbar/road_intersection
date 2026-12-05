use crate::models::*;
use rand::Rng;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub x: f64, 
    pub y: f64, 
    pub dir: Direction, 
    pub origin: Direction,
    pub route: Route,
    pub turned: bool,
}

impl Vehicle {
    pub fn spawn_point(dir: Direction) -> (f64, f64) {
        // المسار اللي على اليمين لكل اتجاه
        let left_lane_center = INTERSECTION_START + (LANE_WIDTH as f64) / 2.0; 
        let right_lane_center = INTERSECTION_START + (LANE_WIDTH as f64) * 1.5; 

        match dir {
            Direction::North => (left_lane_center, -VEHICLE_LEN / 2.0),
            Direction::South => (right_lane_center, WINDOW_SIZE as f64 + VEHICLE_LEN / 2.0),
            Direction::East => (WINDOW_SIZE as f64 + VEHICLE_LEN / 2.0, left_lane_center),
            Direction::West => (-VEHICLE_LEN / 2.0, right_lane_center),
        }
    }

    pub fn try_spawn(vehicles: &[Vehicle], dir: Direction) -> Option<Vehicle> {
        let (sx, sy) = Self::spawn_point(dir);
        let min_dist = VEHICLE_LEN + SAFETY_GAP;

     
        for v in vehicles {
            if v.dir == dir {
                let dist = ((v.x - sx).powi(2) + (v.y - sy).powi(2)).sqrt();
                if dist < min_dist {
                    return None;
                }
            }
        }

        let mut rng = rand::thread_rng();
        let route = match rng.gen_range(0..3) {
            0 => Route::Straight,
            1 => Route::Left,
            _ => Route::Right,
        };

        Some(Vehicle {
            x: sx,
            y: sy,
            dir,
            origin: dir,
            route,
            turned: false,
        })
    }

    pub fn is_before_stop_line(&self) -> bool {
        if self.turned {
            return false;
        }
        match self.origin {
            Direction::North => self.y + VEHICLE_LEN / 2.0 <= INTERSECTION_START,
            Direction::South => self.y - VEHICLE_LEN / 2.0 >= INTERSECTION_END,
            Direction::East => self.x - VEHICLE_LEN / 2.0 >= INTERSECTION_END,
            Direction::West => self.x + VEHICLE_LEN / 2.0 <= INTERSECTION_START,
        }
    }

    pub fn is_inside_intersection(&self) -> bool {
        let half = VEHICLE_LEN / 2.0;
        self.x + half > INTERSECTION_START
            && self.x - half < INTERSECTION_END
            && self.y + half > INTERSECTION_START
            && self.y - half < INTERSECTION_END
    }

    pub fn dimensions(&self) -> (u32, u32) {
        match self.dir {
            Direction::North | Direction::South => (VEHICLE_WIDTH as u32, VEHICLE_LEN as u32),
            Direction::East | Direction::West => (VEHICLE_LEN as u32, VEHICLE_WIDTH as u32),
        }
    }
}

pub fn update_vehicles(vehicles: &mut Vec<Vehicle>, lights: &HashMap<Direction, LightState>) {
    let snapshot = vehicles.clone();
    let min_gap = VEHICLE_LEN + SAFETY_GAP;

    let lane_1 = INTERSECTION_START + (LANE_WIDTH as f64) / 2.0; // 370.0
    let lane_2 = INTERSECTION_START + (LANE_WIDTH as f64) * 1.5; // 430.0

    for (i, v) in vehicles.iter_mut().enumerate() {
        let (dx, dy) = match v.dir {
            Direction::North => (0.0, SPEED),
            Direction::South => (0.0, -SPEED),
            Direction::East => (-SPEED, 0.0),
            Direction::West => (SPEED, 0.0),
        };

        let next_x = v.x + dx;
        let next_y = v.y + dy;

        
        let mut blocked = false;
        if v.is_before_stop_line() {
            let light = lights.get(&v.origin).copied().unwrap_or(LightState::Red);
            if light == LightState::Red {
                let crosses_line = match v.origin {
                    Direction::North => next_y + VEHICLE_LEN / 2.0 > INTERSECTION_START,
                    Direction::South => next_y - VEHICLE_LEN / 2.0 < INTERSECTION_END,
                    Direction::East => next_x - VEHICLE_LEN / 2.0 < INTERSECTION_END,
                    Direction::West => next_x + VEHICLE_LEN / 2.0 > INTERSECTION_START,
                };
                if crosses_line {
                    blocked = true;
                }
            }
        }

      
        if !blocked {
            for (j, other) in snapshot.iter().enumerate() {
                if i == j {
                    continue;
                }
                let is_ahead = match v.dir {
                    Direction::North => (other.x - v.x).abs() < 20.0 && other.y > v.y && (other.y - next_y) < min_gap,
                    Direction::South => (other.x - v.x).abs() < 20.0 && other.y < v.y && (next_y - other.y) < min_gap,
                    Direction::East => (other.y - v.y).abs() < 20.0 && other.x < v.x && (next_x - other.x) < min_gap,
                    Direction::West => (other.y - v.y).abs() < 20.0 && other.x > v.x && (other.x - next_x) < min_gap,
                };
                if is_ahead {
                    blocked = true;
                    break;
                }
            }
        }

        if blocked {
            continue;
        }

        v.x = next_x;
        v.y = next_y;


        if !v.turned && v.route != Route::Straight {
            match (v.origin, v.route) {
                // جاي من North (x = 370)
                (Direction::North, Route::Right) if v.y >= lane_1 => {
                    v.y = lane_1;
                    v.dir = Direction::East; 
                    v.turned = true;
                }
                (Direction::North, Route::Left) if v.y >= lane_2 => {
                    v.y = lane_2;
                    v.dir = Direction::West; 
                    v.turned = true;
                }
                // جاي من South (x = 430)
                (Direction::South, Route::Right) if v.y <= lane_2 => {
                    v.y = lane_2;
                    v.dir = Direction::West; 
                    v.turned = true;
                }
                (Direction::South, Route::Left) if v.y <= lane_1 => {
                    v.y = lane_1;
                    v.dir = Direction::East;
                    v.turned = true;
                }
                // جاي من East (y = 370)
                (Direction::East, Route::Right) if v.x <= lane_2 => {
                    v.x = lane_2;
                    v.dir = Direction::South; 
                    v.turned = true;
                }
                (Direction::East, Route::Left) if v.x <= lane_1 => {
                    v.x = lane_1;
                    v.dir = Direction::North;
                    v.turned = true;
                }
                
                (Direction::West, Route::Right) if v.x >= lane_1 => {
                    v.x = lane_1;
                    v.dir = Direction::North;
                    v.turned = true;
                }
                (Direction::West, Route::Left) if v.x >= lane_2 => {
                    v.x = lane_2;
                    v.dir = Direction::South; 
                    v.turned = true;
                }
                _ => {}
            }
        }
    }


    let margin = 60.0;
    vehicles.retain(|v| {
        v.x >= -margin
            && v.x <= WINDOW_SIZE as f64 + margin
            && v.y >= -margin
            && v.y <= WINDOW_SIZE as f64 + margin
    });
}