use snake_sdk::{
    move_snake, observe, set_direction, sleep_remaining_tick, Direction,
    ObservationItem,
};

const FLOOD_FILL_LIMIT: usize = 500;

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
        let scan_range = 12u32;
        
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

        // Find the best safe move using flood-fill to avoid traps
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

            // Flood fill to check how much space is available from this position
            let space = flood_fill(nx, ny, width, height);
            
            // Skip moves that lead to trapped positions (not enough space)
            if space < 20 {
                continue;
            }

            // Safe move - calculate score
            let mut score = 0i32;

            // Distance to walls (prefer staying away)
            let dist_left = nx as i32;
            let dist_right = width as i32 - 1 - nx as i32;
            let dist_top = ny as i32;
            let dist_bottom = height as i32 - 1 - ny as i32;
            let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
            score += min_wall_dist * 10;

            // Prefer continuing in current direction (less turning)
            if dir == current_direction {
                score += 50;
            }

            // Bonus for available space
            score += space as i32 / 10;

            // If we found food, prioritize moves that get closer to it
            if let Some((fx, fy)) = food_pos {
                let current_dist = manhattan_distance(x, y, fx, fy);
                let next_dist = manhattan_distance(nx, ny, fx, fy);
                let dist_improvement = current_dist as i32 - next_dist as i32;
                score += dist_improvement * 100;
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

fn flood_fill(start_x: u32, start_y: u32, width: u32, height: u32) -> usize {
    let mut visited = [[false; 64]; 64]; // Assume max 64x64 arena
    let mut count = 0;
    let mut stack = Vec::new();
    
    if start_x >= width || start_y >= height {
        return 0;
    }
    
    visited[start_y as usize][start_x as usize] = true;
    stack.push((start_x, start_y));
    
    while let Some((cx, cy)) = stack.pop() {
        count += 1;
        if count > FLOOD_FILL_LIMIT {
            return count;
        }
        
        // Check all 4 directions
        let neighbors = [
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
        ];
        
        for (nx, ny) in neighbors {
            if nx >= width || ny >= height {
                continue;
            }
            
            if visited[ny as usize][nx as usize] {
                continue;
            }
            
            let obs = observe(nx, ny);
            match obs.item {
                Some(ObservationItem::SnakeHead(_)) | Some(ObservationItem::SnakeBody(_)) => {
                    continue;
                }
                _ => {}
            }
            
            visited[ny as usize][nx as usize] = true;
            stack.push((nx, ny));
        }
    }
    
    count
}
