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

        // Scan for food nearby (small radius for speed)
        let food_pos = find_food_nearby(x, y, 8);

        // Score each possible move
        let mut best_direction = current_direction;
        let mut best_score = i32::MIN;

        for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
            if dir == opposite {
                continue;
            }

            let (nx, ny) = next_pos(x, y, dir);

            // Check bounds
            if nx >= width || ny >= height {
                continue;
            }

            // Check what's at this position
            let obs = observe(nx, ny);
            match obs.item {
                Some(ObservationItem::SnakeHead(_)) => continue,
                Some(ObservationItem::SnakeBody(_)) => continue,
                _ => {}
            }

            // Score this move
            let score = score_move(nx, ny, x, y, dir, current_direction, &food_pos, width, height);

            if score > best_score {
                best_score = score;
                best_direction = dir;
            }
        }

        // Fallback: if no safe move, try any valid move
        if best_score < 0 {
            for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
                let (nx, ny) = next_pos(x, y, dir);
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

fn next_pos(x: u32, y: u32, dir: Direction) -> (u32, u32) {
    match dir {
        Direction::North => (x, y.wrapping_sub(1)),
        Direction::South => (x, y + 1),
        Direction::East => (x + 1, y),
        Direction::West => (x.wrapping_sub(1), y),
    }
}

fn find_food_nearby(head_x: u32, head_y: u32, radius: u32) -> Option<(u32, u32)> {
    let width = snake_sdk::get_arena_size().0;
    let height = snake_sdk::get_arena_size().1;
    
    // Scan in a spiral pattern outward from head
    for dist in 0..=radius {
        let start_x = if head_x >= dist { head_x - dist } else { 0 };
        let end_x = (head_x + dist).min(width - 1);
        let start_y = if head_y >= dist { head_y - dist } else { 0 };
        let end_y = (head_y + dist).min(height - 1);
        
        for y in start_y..=end_y {
            for x in start_x..=end_x {
                let obs = observe(x, y);
                if matches!(obs.item, Some(ObservationItem::Food(_))) {
                    return Some((x, y));
                }
            }
        }
    }
    
    None
}

fn score_move(nx: u32, ny: u32, x: u32, y: u32, dir: Direction, 
              current_dir: Direction, food_pos: &Option<(u32, u32)>,
              width: u32, height: u32) -> i32 {
    let mut score = 0i32;

    // Wall distance (strong preference for center)
    let dist_left = nx as i32;
    let dist_right = width as i32 - 1 - nx as i32;
    let dist_top = ny as i32;
    let dist_bottom = height as i32 - 1 - ny as i32;
    let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
    score += min_wall_dist * 15;

    // Prefer continuing straight
    if dir == current_dir {
        score += 40;
    }

    // Food attraction
    if let Some((fx, fy)) = food_pos {
        let current_dist = manhattan_distance(x, y, *fx, *fy);
        let next_dist = manhattan_distance(nx, ny, *fx, *fy);
        let improvement = current_dist as i32 - next_dist as i32;
        score += improvement * 60;
    }

    // Look ahead: check if next cell after this one is also safe
    let (nnx, nny) = next_pos(nx, ny, dir);
    let next_safe = nnx < width && nny < height && is_safe_cell(nnx, nny);
    if next_safe {
        score += 25;
    }

    // Look ahead 2 steps
    if next_safe {
        let (nnnx, nnny) = next_pos(nnx, nny, dir);
        if nnnx < width && nnny < height && is_safe_cell(nnnx, nnny) {
            score += 15;
        }
    }

    // Bonus for moves with more open neighbors (avoid dead ends)
    let open_neighbors = count_open_neighbors(nx, ny, width, height);
    if open_neighbors >= 3 {
        score += 30;
    } else if open_neighbors >= 2 {
        score += 15;
    } else if open_neighbors <= 1 {
        score -= 50; // Avoid dead ends
    }

    score
}

fn is_safe_cell(x: u32, y: u32) -> bool {
    let obs = observe(x, y);
    match obs.item {
        Some(ObservationItem::SnakeHead(_)) | Some(ObservationItem::SnakeBody(_)) => false,
        _ => true,
    }
}

fn count_open_neighbors(x: u32, y: u32, width: u32, height: u32) -> u32 {
    let mut count = 0;
    
    for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
        let (nx, ny) = next_pos(x, y, dir);
        if nx >= width || ny >= height {
            continue;
        }
        let obs = observe(nx, ny);
        match obs.item {
            Some(ObservationItem::SnakeHead(_)) | Some(ObservationItem::SnakeBody(_)) => {},
            _ => { count += 1; }
        }
    }
    
    count
}

fn manhattan_distance(x1: u32, y1: u32, x2: u32, y2: u32) -> u32 {
    let dx = if x1 > x2 { x1 - x2 } else { x2 - x1 };
    let dy = if y1 > y2 { y1 - y2 } else { y2 - y1 };
    dx + dy
}
