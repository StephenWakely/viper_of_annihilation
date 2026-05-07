use snake_sdk::{
    move_snake, observe, set_direction, sleep_remaining_tick, Direction,
    ObservationItem,
};

#[no_mangle]
extern "C" fn main() {
    let (width, height) = snake_sdk::get_arena_size();
    let mut current_direction = Direction::North;

    loop {
        let (x, y) = snake_sdk::get_current_pos();
        
        // Get the opposite direction (can't go back)
        let opposite = match current_direction {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        };

        // Scan for food in a larger area around the snake
        let mut food_pos = None;
        let scan_range = 15u32;
        
        for dy in 0..scan_range {
            for dx in 0..scan_range {
                let check_points = [
                    (x.wrapping_add(dx), y.wrapping_add(dy)),
                    (x.wrapping_sub(dx), y.wrapping_add(dy)),
                    (x.wrapping_add(dx), y.wrapping_sub(dy)),
                    (x.wrapping_sub(dx), y.wrapping_sub(dy)),
                ];
                
                for (fx, fy) in check_points {
                    if fx < width && fy < height {
                        let obs = observe(fx, fy);
                        if matches!(obs.item, Some(ObservationItem::Food(_))) {
                            food_pos = Some((fx, fy));
                            break;
                        }
                    }
                }
                if food_pos.is_some() {
                    break;
                }
            }
            if food_pos.is_some() {
                break;
            }
        }

        // Find the best safe move
        let mut best_direction = current_direction;
        let mut best_score = i32::MIN;

        for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
            // Skip opposite direction
            if dir == opposite {
                continue;
            }

            // Calculate next position
            let (nx, ny) = match dir {
                Direction::North => (x, y.wrapping_sub(1)),
                Direction::South => (x, y + 1),
                Direction::East => (x + 1, y),
                Direction::West => (x.wrapping_sub(1), y),
            };

            // Check if out of bounds
            if nx >= width || ny >= height {
                continue;
            }

            // Check what's at the next position
            let obs = observe(nx, ny);
            match obs.item {
                Some(ObservationItem::SnakeHead(_)) => continue,
                Some(ObservationItem::SnakeBody(_)) => continue,
                _ => {}
            }

            // Safe move - calculate score
            let mut score = 0i32;

            // Distance to walls (prefer staying away - stronger weight)
            let dist_left = nx as i32;
            let dist_right = width as i32 - 1 - nx as i32;
            let dist_top = ny as i32;
            let dist_bottom = height as i32 - 1 - ny as i32;
            let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
            score += min_wall_dist * 20;

            // Prefer continuing in current direction (less turning)
            if dir == current_direction {
                score += 30;
            }

            // If we found food, prioritize moves that get closer to it
            if let Some((fx, fy)) = food_pos {
                let current_dist = manhattan_distance(x, y, fx, fy);
                let next_dist = manhattan_distance(nx, ny, fx, fy);
                let dist_improvement = current_dist as i32 - next_dist as i32;
                score += dist_improvement * 50;
            }

            if score > best_score {
                best_score = score;
                best_direction = dir;
            }
        }

        // If no safe move found, try any move (including reversing)
        if best_score < 0 {
            for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
                let (nx, ny) = match dir {
                    Direction::North => (x, y.wrapping_sub(1)),
                    Direction::South => (x, y + 1),
                    Direction::East => (x + 1, y),
                    Direction::West => (x.wrapping_sub(1), y),
                };

                if nx < width && ny < height {
                    best_direction = dir;
                    break;
                }
            }
        }

        current_direction = best_direction;
        set_direction(current_direction);

        move_snake();
        sleep_remaining_tick();
    }
}

fn manhattan_distance(x1: u32, y1: u32, x2: u32, y2: u32) -> u32 {
    let dx = if x1 > x2 { x1 - x2 } else { x2 - x1 };
    let dy = if y1 > y2 { y1 - y2 } else { y2 - y1 };
    dx + dy
}
