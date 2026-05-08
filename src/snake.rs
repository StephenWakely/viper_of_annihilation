use crate::sdk::{Direction, ObservationItem, Sdk};

const MAX_LEN: usize = 200;

/// Cache of our own body segments.
/// segments[0] = head, segments[length-1] = tail
#[cfg_attr(test, derive(Clone))]
pub struct BodyCache {
    pub segments: [(u32, u32); MAX_LEN],
    pub length: usize,
    pub ready: bool,
}

impl BodyCache {
    pub fn new() -> Self {
        Self {
            segments: [(0, 0); MAX_LEN],
            length: 0,
            ready: false,
        }
    }

    /// Check if (x,y) is one of our body segments
    pub fn contains(&self, x: u32, y: u32) -> bool {
        for i in 0..self.length {
            if self.segments[i].0 == x && self.segments[i].1 == y {
                return true;
            }
        }
        false
    }

    /// Update body cache after a move.
    /// new_head = where the head moved to
    /// new_length = get_length() called AFTER move_snake()
    pub fn advance(&mut self, new_head: (u32, u32), new_length: u32) {
        let new_len = new_length as usize;
        if new_len > MAX_LEN {
            return;
        }

        if !self.ready {
            // First tick: initialize with just the head
            self.segments[0] = new_head;
            self.length = 1.min(new_len);
            self.ready = true;
            return;
        }

        let old_len = self.length;
        let grew = new_len > old_len;

        // Save old tail position BEFORE shifting (needed if we grew)
        let old_tail = if old_len > 0 { self.segments[old_len - 1] } else { new_head };

        // Shift body: segments[i] = segments[i-1]
        for i in (1..old_len).rev() {
            self.segments[i] = self.segments[i - 1];
        }

        // Insert new head
        self.segments[0] = new_head;

        // If we grew, the tail stays at old position
        if grew && new_len <= MAX_LEN {
            for i in old_len..new_len {
                self.segments[i] = old_tail;
            }
        }

        self.length = new_len;
    }

    pub fn tail(&self) -> Option<(u32, u32)> {
        if self.length == 0 { None } else { Some(self.segments[self.length - 1]) }
    }
}

/// Main snake game logic
pub struct Snake<S: Sdk> {
    sdk: S,
}

impl<S: Sdk> Snake<S> {
    pub fn new(sdk: S) -> Self {
        Self { sdk }
    }

    pub fn run(&mut self) {
        let (width, height) = self.sdk.get_arena_size();
        let mut current_direction = Direction::North;
        let mut body = BodyCache::new();

        loop {
            let (x, y) = self.sdk.get_current_pos();
            let our_id = self.sdk.get_id();

            // Get the opposite direction (can't go back)
            let opposite = match current_direction {
                Direction::North => Direction::South,
                Direction::South => Direction::North,
                Direction::East => Direction::West,
                Direction::West => Direction::East,
            };

            // CRITICAL: IMMEDIATE WALL COLLISION CHECK - BEFORE ANY PATHFINDING
            // Check if we're moving toward a wall that's too close
            // This is the ACTUAL collision scenario - we're heading into a wall!
            let (_nx_current, _ny_current) = Self::next_pos(x, y, current_direction);
            let dist_in_current_dir = Self::distance_in_direction(x, y, current_direction, width, height);
            
            // CRITICAL: If we're within 2 cells in our CURRENT direction, we MUST turn!
            if dist_in_current_dir <= 2 {
                // We're heading straight into a wall! Find ANY safe direction that's not toward the wall
                let mut found_safe_turn = false;
                
                // Try perpendicular directions first (less drastic than reversing)
                let perpendicular_dirs = Self::get_perpendicular_directions(current_direction);
                
                for perp_dir in perpendicular_dirs {
                    let (px, py) = Self::next_pos(x, y, perp_dir);
                    if Self::is_valid_position(px, py, width, height) 
                        && !body.contains(px, py)
                        && !self.is_blocked_by_opponent(px, py) {
                        current_direction = perp_dir;
                        found_safe_turn = true;
                        break;
                    }
                }
                
                // If perpendicular doesn't work, try opposite direction
                if !found_safe_turn {
                    let (ox, oy) = Self::next_pos(x, y, opposite);
                    if Self::is_valid_position(ox, oy, width, height)
                        && !body.contains(ox, oy)
                        && !self.is_blocked_by_opponent(ox, oy) {
                        current_direction = opposite;
                        found_safe_turn = true;
                    }
                }
                
                if found_safe_turn {
                    self.sdk.set_direction(current_direction);
                    let new_head = Self::next_pos(x, y, current_direction);
                    self.sdk.move_snake();
                    let new_length = self.sdk.get_length();
                    body.advance(new_head, new_length);
                    self.sdk.sleep_remaining_tick();
                    continue; // Skip all other processing
                }
                // If no safe turn found, fall through to normal processing
            }

            // Only do expensive food scanning if we're NOT in immediate danger
            let food_pos = self.find_food_nearby(x, y, 12, our_id, &body);

            // Score each possible move (including opposite direction for safety)
            let mut best_direction: Option<Direction> = None;
            let mut best_score = i32::MIN;

            for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
                let (nx, ny) = Self::next_pos(x, y, dir);

                // Check bounds FIRST
                if !Self::is_valid_position(nx, ny, width, height) {
                    continue;
                }

                // Check our body cache (FREE - no observe call)
                if body.contains(nx, ny) {
                    continue;
                }

                // Not our body - observe to check for opponent/food
                let obs = self.sdk.observe(nx, ny);
                match obs.item {
                    Some(ObservationItem::SnakeHead(_)) => continue,
                    Some(ObservationItem::SnakeBody(_)) => continue,
                    _ => {}
                }

                // Score this move
                let score = self.score_move(
                    nx, ny, x, y, dir, current_direction, &food_pos, width, height, &body
                );

                // Track best valid move
                if score > best_score {
                    best_score = score;
                    best_direction = Some(dir);
                } else if score == best_score {
                    // Randomized tie-breaking
                    if self.sdk.rand(0, 2) == 1 {
                        best_direction = Some(dir);
                    }
                }
            }

            // If no valid move found, try the opposite direction as last resort
            let final_direction = if let Some(dir) = best_direction {
                dir
            } else {
                let (ox, oy) = Self::next_pos(x, y, opposite);
                if Self::is_valid_position(ox, oy, width, height) && !body.contains(ox, oy) {
                    opposite
                } else {
                    current_direction
                }
            };

            current_direction = final_direction;
            self.sdk.set_direction(current_direction);

            // Compute new head position
            let new_head = Self::next_pos(x, y, current_direction);

            self.sdk.move_snake();

            // Update body cache AFTER move (with new length)
            let new_length = self.sdk.get_length();
            body.advance(new_head, new_length);

            self.sdk.sleep_remaining_tick();
        }
    }

    pub(crate) fn next_pos(x: u32, y: u32, dir: Direction) -> (u32, u32) {
        match dir {
            Direction::North => (x, y.saturating_sub(1)),
            Direction::South => (x, y + 1),
            Direction::East => (x + 1, y),
            Direction::West => (x.saturating_sub(1), y),
        }
    }

    /// Check if a position is within arena bounds
    pub(crate) fn is_valid_position(x: u32, y: u32, width: u32, height: u32) -> bool {
        x < width && y < height
    }

    /// Calculate distance to wall in a given direction
    pub(crate) fn distance_in_direction(x: u32, y: u32, dir: Direction, width: u32, height: u32) -> u32 {
        match dir {
            Direction::North => y,                    // Distance to y=0
            Direction::South => height - 1 - y,       // Distance to y=height-1
            Direction::East => width - 1 - x,         // Distance to x=width-1
            Direction::West => x,                     // Distance to x=0
        }
    }

    /// Get perpendicular directions (90 degree turns)
    pub(crate) fn get_perpendicular_directions(dir: Direction) -> [Direction; 2] {
        match dir {
            Direction::North => [Direction::East, Direction::West],
            Direction::South => [Direction::East, Direction::West],
            Direction::East => [Direction::North, Direction::South],
            Direction::West => [Direction::North, Direction::South],
        }
    }

    /// Check if a position is blocked by opponent (requires SDK call)
    fn is_blocked_by_opponent(&self, x: u32, y: u32) -> bool {
        let obs = self.sdk.observe(x, y);
        match obs.item {
            Some(ObservationItem::SnakeHead(info)) => info.snake_id != self.sdk.get_id(),
            Some(ObservationItem::SnakeBody(info)) => info.snake_id != self.sdk.get_id(),
            _ => false,
        }
    }

}

impl<S: Sdk> Snake<S> {
    fn find_food_nearby(
        &self,
        head_x: u32,
        head_y: u32,
        radius: u32,
        _our_id: u32,
        body: &BodyCache,
    ) -> Option<(u32, u32)> {
        let (width, height) = self.sdk.get_arena_size();

        for dist in 0..=radius {
            let min_x = if head_x >= dist { head_x - dist } else { 0 };
            let max_x = head_x + dist;
            let min_y = if head_y >= dist { head_y - dist } else { 0 };
            let max_y = head_y + dist;

            for y in min_y..=max_y.min(height - 1) {
                for x in min_x..=max_x.min(width - 1) {
                    // Skip our own body (free check, saves observe call)
                    if body.contains(x, y) {
                        continue;
                    }

                    let obs = self.sdk.observe(x, y);
                    match obs.item {
                        Some(ObservationItem::Food(_)) => {
                            return Some((x, y));
                        }
                        Some(ObservationItem::SnakeHead(_)) => {}
                        _ => {}
                    }
                }
            }
        }

        None
    }

    pub(crate) fn score_move(
        &self,
        nx: u32, ny: u32, x: u32, y: u32, dir: Direction,
        current_dir: Direction, food_pos: &Option<(u32, u32)>,
        width: u32, height: u32,
        body: &BodyCache,
    ) -> i32 {
        // CRITICAL: Early return for out-of-bounds positions to prevent overflow
        if !Self::is_valid_position(nx, ny, width, height) {
            return i32::MIN / 2; // Very negative but not MIN to avoid overflow issues
        }

        let mut score = 0i32;

        // Wall distance - now safe since we know nx, ny are in bounds
        let dist_left = nx as i32;
        let dist_right = width as i32 - 1 - nx as i32;
        let dist_top = ny as i32;
        let dist_bottom = height as i32 - 1 - ny as i32;
        let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
        score += min_wall_dist * 30;

        // Prefer continuing straight
        if dir == current_dir {
            score += 25;
        }

        // Food attraction
        if let Some((fx, fy)) = food_pos {
            let current_dist = Self::manhattan_distance(x, y, *fx, *fy);
            let next_dist = Self::manhattan_distance(nx, ny, *fx, *fy);
            let improvement = current_dist as i32 - next_dist as i32;
            score += improvement * 40;
        }

        // Look ahead 1 step (use body cache to skip observe)
        let (nnx, nny) = Self::next_pos(nx, ny, dir);
        if Self::is_valid_position(nnx, nny, width, height) {
            if body.contains(nnx, nny) {
                score -= 20;
            } else {
                let obs = self.sdk.observe(nnx, nny);
                match obs.item {
                    Some(ObservationItem::SnakeHead(_)) | Some(ObservationItem::SnakeBody(_)) => {
                        score -= 20;
                    }
                    _ => { score += 20; }
                }
            }
        } else {
            // Next step would go out of bounds - heavily penalize
            score -= 100;
        }

        // Open neighbors bonus (use body cache to skip observe on our body)
        let open_neighbors = self.count_open_neighbors(nx, ny, width, height, body);
        if open_neighbors >= 3 {
            score += 50;
        } else if open_neighbors >= 2 {
            score += 25;
        } else if open_neighbors <= 1 {
            score -= 80;
        }

        score
    }

    pub(crate) fn count_open_neighbors(
        &self, x: u32, y: u32, width: u32, height: u32, body: &BodyCache,
    ) -> u32 {
        let mut count = 0;

        for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
            let (nx, ny) = Self::next_pos(x, y, dir);
            // CRITICAL: Check bounds BEFORE any other processing
            if !Self::is_valid_position(nx, ny, width, height) {
                continue;
            }
            // Check body cache first (free)
            if body.contains(nx, ny) {
                continue;
            }
            let obs = self.sdk.observe(nx, ny);
            match obs.item {
                Some(ObservationItem::SnakeHead(_)) | Some(ObservationItem::SnakeBody(_)) => {},
                _ => { count += 1; }
            }
        }

        count
    }

    pub(crate) fn manhattan_distance(x1: u32, y1: u32, x2: u32, y2: u32) -> u32 {
        let dx = if x1 > x2 { x1 - x2 } else { x2 - x1 };
        let dy = if y1 > y2 { y1 - y2 } else { y2 - y1 };
        dx + dy
    }
}
