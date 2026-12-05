use crate::models::*;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct TrafficController {
    pub lights: HashMap<Direction, LightState>,
    current_idx: usize,
    last_switch: Instant,
    all_red_clearance: bool,
    clearance_start: Instant,
}

impl TrafficController {
    pub fn new() -> Self {
        let mut lights = HashMap::new();
        for dir in Direction::ALL {
            lights.insert(dir, LightState::Red);
        }
        lights.insert(Direction::ALL[0], LightState::Green);

        Self {
            lights,
            current_idx: 0,
            last_switch: Instant::now(),
            all_red_clearance: false,
            clearance_start: Instant::now(),
        }
    }

    pub fn max_capacity() -> usize {
        (LANE_LENGTH / (VEHICLE_LEN + SAFETY_GAP)).floor() as usize
    }

    pub fn update(&mut self, queues: &HashMap<Direction, usize>, intersection_busy: bool) {
        let current_dir = Direction::ALL[self.current_idx];
        let capacity = Self::max_capacity();
        let current_queue = *queues.get(&current_dir).unwrap_or(&0);
        let any_other_waiting = Direction::ALL
            .iter()
            .any(|&d| d != current_dir && *queues.get(&d).unwrap_or(&0) > 0);

        if self.all_red_clearance {
            if !intersection_busy || self.clearance_start.elapsed() >= Duration::from_millis(1500) {
                self.all_red_clearance = false;
                self.current_idx = self.pick_next_direction(queues, capacity);
                self.set_only_green(Direction::ALL[self.current_idx]);
                self.last_switch = Instant::now();
            }
            return;
        }

        let allowed_duration = if current_queue >= capacity {
            Duration::from_secs(5) 
        } else {
            Duration::from_secs(3) // الحالة العادية
        };

        let elapsed = self.last_switch.elapsed();

   
        let time_expired = elapsed >= allowed_duration && any_other_waiting;
        let lane_emptied_early = current_queue == 0 && elapsed >= Duration::from_millis(800) && any_other_waiting;

        if time_expired || lane_emptied_early {
            for dir in Direction::ALL {
                self.lights.insert(dir, LightState::Red);
            }
            self.all_red_clearance = true;
            self.clearance_start = Instant::now();
        }
    }

    fn pick_next_direction(&self, queues: &HashMap<Direction, usize>, capacity: usize) -> usize {
      
        for step in 1..=3 {
            let idx = (self.current_idx + step) % 4;
            let dir = Direction::ALL[idx];
            if *queues.get(&dir).unwrap_or(&0) >= capacity {
                return idx;
            }
        }

      
        for step in 1..=4 {
            let idx = (self.current_idx + step) % 4;
            let dir = Direction::ALL[idx];
            if *queues.get(&dir).unwrap_or(&0) > 0 {
                return idx;
            }
        }

     
        (self.current_idx + 1) % 4
    }

    fn set_only_green(&mut self, green_dir: Direction) {
        for dir in Direction::ALL {
            self.lights.insert(
                dir,
                if dir == green_dir {
                    LightState::Green
                } else {
                    LightState::Red
                },
            );
        }
    }
}