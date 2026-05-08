use snake_sdk::{
    move_snake, observe, set_direction, sleep_remaining_tick, Direction,
    ObservationItem,
};

// Track opponent head over last 3 ticks for prediction
struct OpponentTracker {
    prev_heads: [(u32, u32); 3],
    idx: usize,
    active: bool,
}

impl OpponentTracker {
    fn new() -> Self {
        Self {
            prev_heads: [(0, 0); 3],
            idx: 0,
            active: false,
        }
    }

    fn update(&mut self, opp_head: (u32, u32)) {
        self.active = true;
        self.prev_heads[self.idx] = opp_head;
        self.idx = (self.idx + 1) % 3;
    }

    /// Predict opponent's next position based on recent movement
    fn predict_next(&self) -> Option<(u32, u32)> {
        if !self.active {
            return None;
        }

        let latest = self.prev_heads[self.idx];
        let prev_idx = if self.idx == 0 { 2 } else { self.idx - 1 };
        let prev = self.prev_heads[prev_idx];

        let dx = if latest.0 > prev.0 { 1 } else if latest.0 < prev.0 { -1 } else { 0 };
        let dy = if latest.1 > prev.1 { 1 } else if latest.1 < prev.1 { -1 } else { 0 };

        let nx = if dx > 0 { latest.0 + 1 } else if dx < 0 { latest.0.wrapping_sub(1) } else { latest.0 };
        let ny = if dy > 0 { latest.1 + 1 } else if dy < 0 { latest.1.wrapping_sub(1) } else { latest.1 };

        Some((nx, ny))
    }
}

#[no_mangle]
extern "C" fn main() {
    let (width, height) = snake_sdk::get_arena_size();
    let mut current_direction = Direction::North;
    let mut opponent_tracker = OpponentTracker::new();

    loop {
        let (x, y) = snake_sdk::get_current_pos();
        let our_id = snake_sdk::get_id();

        // Get the opposite direction (can't go back)
        let opposite = match current_direction {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        };

        // Scan for food nearby (also track opponent head from these observations)
        let mut opp_head_found: Option<(u32, u32)> = None;
        let food_pos = find_food_nearby(x, y, 12, our_id, &mut opp_head_found);

        // If we found opponent head during food scan, track it
        if let Some(oh) = opp_head_found {
            opponent_tracker.update(oh);
        }

        // Predict opponent position
        let opp_predicted = opponent_tracker.predict_next();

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
                Some(ObservationItem::SnakeHead(info)) => {
                    // Track opponent head if we see one (but don't move into it)
                    if info.snake_id != our_id {
                        opponent_tracker.update((nx, ny));
                    }
                    continue;
                }
                Some(ObservationItem::SnakeBody(_)) => continue,
                _ => {}
            }

            // Score this move
            let score = score_move(nx, ny, x, y, dir, current_direction, &food_pos, width, height, &opp_predicted);

            // Randomized tie-breaking
            if score > best_score {
                best_score = score;
                best_direction = dir;
            } else if score == best_score {
                if snake_sdk::rand(0, 2) == 1 {
                    best_direction = dir;
                }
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

fn find_food_nearby(head_x: u32, head_y: u32, radius: u32, our_id: u32, opp_head_out: &mut Option<(u32, u32)>) -> Option<(u32, u32)> {
    let width = snake_sdk::get_arena_size().0;
    let height = snake_sdk::get_arena_size().1;
    
    // Scan in expanding squares from head
    for dist in 0..=radius {
        let min_x = if head_x >= dist { head_x - dist } else { 0 };
        let max_x = head_x + dist;
        let min_y = if head_y >= dist { head_y - dist } else { 0 };
        let max_y = head_y + dist;
        
        for y in min_y..=max_y.min(height - 1) {
            for x in min_x..=max_x.min(width - 1) {
                let obs = observe(x, y);
                match obs.item {
                    Some(ObservationItem::Food(_)) => {
                        return Some((x, y));
                    }
                    Some(ObservationItem::SnakeHead(info)) => {
                        // Track opponent head from food scan observations (free!)
                        if info.snake_id != our_id {
                            *opp_head_out = Some((x, y));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    
    None
}

fn score_move(nx: u32, ny: u32, x: u32, y: u32, dir: Direction, 
              current_dir: Direction, food_pos: &Option<(u32, u32)>,
              width: u32, height: u32,
              opp_predicted: &Option<(u32, u32)>) -> i32 {
    let mut score = 0i32;

    // Wall distance
    let dist_left = nx as i32;
    let dist_right = width as i32 - 1 - nx as i32;
    let dist_top = ny as i32;
    let dist_bottom = height as i32 - 1 - ny as i32;
    let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
    score += min_wall_dist * 30;

    // Opponent head prediction - avoid predicted positions
    if let Some((px, py)) = opp_predicted {
        if nx == *px && ny == *py {
            score -= 200;
        } else {
            let adj = manhattan_distance(nx, ny, *px, *py);
            if adj == 1 {
                score -= 20;
            }
        }
    }

    // Prefer continuing straight
    if dir == current_dir {
        score += 25;
    }

    // Food attraction
    if let Some((fx, fy)) = food_pos {
        let current_dist = manhattan_distance(x, y, *fx, *fy);
        let next_dist = manhattan_distance(nx, ny, *fx, *fy);
        let improvement = current_dist as i32 - next_dist as i32;
        score += improvement * 60;
    }

    // Look ahead 1 step
    let (nnx, nny) = next_pos(nx, ny, dir);
    if nnx < width && nny < height {
        let obs = observe(nnx, nny);
        match obs.item {
            Some(ObservationItem::SnakeHead(_)) | Some(ObservationItem::SnakeBody(_)) => {},
            _ => { score += 20; }
        }
    }

    // Open neighbors bonus (increased)
    let open_neighbors = count_open_neighbors(nx, ny, width, height);
    if open_neighbors >= 3 {
        score += 50;
    } else if open_neighbors >= 2 {
        score += 25;
    } else if open_neighbors <= 1 {
        score -= 80;
    }

    score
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
