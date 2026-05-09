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
        let mut current_direction: Option<Direction> = None;
        let mut body = BodyCache::new();

        loop {
            let (x, y) = self.sdk.get_current_pos();
            let _our_id = self.sdk.get_id();

            // CRITICAL: Initialize direction safely based on position
            // Don't start moving toward a wall!
            if current_direction.is_none() {
                current_direction = Some(Self::find_safe_initial_direction(x, y, width, height));
            }
            let current_dir = current_direction.unwrap();

            // Get the opposite direction (can't go back)
            let opposite = match current_dir {
                Direction::North => Direction::South,
                Direction::South => Direction::North,
                Direction::East => Direction::West,
                Direction::West => Direction::East,
            };

            // CRITICAL: IMMEDIATE WALL COLLISION CHECK - BEFORE ANY PATHFINDING
            // Check if we're moving toward a wall that's too close
            // This is the ACTUAL collision scenario - we're heading into a wall!
            let dist_in_current_dir = Self::distance_in_direction(x, y, current_dir, width, height);

            // CRITICAL: If we're within 2 cells in our CURRENT direction, we MUST turn!
            let mut emergency_direction: Option<Direction> = None;
            if dist_in_current_dir <= 2 {
                // We're heading straight into a wall! Find ANY safe direction that's not toward the wall

                // Try perpendicular directions first (less drastic than reversing)
                let perpendicular_dirs = Self::get_perpendicular_directions(current_dir);

                for perp_dir in perpendicular_dirs {
                    let (px, py) = Self::next_pos(x, y, perp_dir);
                    if Self::is_valid_position(px, py, width, height)
                        && !body.contains(px, py)
                        && !self.is_blocked_by_opponent(px, py) {
                        emergency_direction = Some(perp_dir);
                        break;
                    }
                }

                // If perpendicular doesn't work, try opposite direction
                if emergency_direction.is_none() {
                    let (ox, oy) = Self::next_pos(x, y, opposite);
                    if Self::is_valid_position(ox, oy, width, height)
                        && !body.contains(ox, oy)
                        && !self.is_blocked_by_opponent(ox, oy) {
                        emergency_direction = Some(opposite);
                    }
                }

                // If emergency direction found, execute immediately
                if let Some(emergency_dir) = emergency_direction {
                    current_direction = Some(emergency_dir);
                    self.sdk.set_direction(emergency_dir);
                    let new_head = Self::next_pos(x, y, emergency_dir);
                    self.sdk.move_snake();
                    let new_length = self.sdk.get_length();
                    body.advance(new_head, new_length);
                    self.sdk.sleep_remaining_tick();
                    continue; // Skip all other processing
                }
                // If no safe turn found, we're trapped - fall through but mark current_dir as dangerous
            }

            // CRITICAL: If we detected wall danger but couldn't turn, we MUST NOT continue in current direction
            let dangerous_direction = if dist_in_current_dir <= 2 && emergency_direction.is_none() {
                Some(current_dir)  // Current direction is dangerous, must avoid
            } else {
                None
            };

            // Simple food scanning - scan nearby area every tick
            let food_pos = self.scan_food_nearby(x, y, 10, &body);

            // Score each possible move (including opposite direction for safety)
            let mut best_direction: Option<Direction> = None;
            let mut best_score = i32::MIN;
            let current_dir_for_scoring = current_direction.unwrap_or(Direction::North);

            // Track opponent head and tail positions
            let mut opponent_head: Option<(u32, u32)> = None;
            let mut opponent_tail_estimate: Option<(u32, u32)> = None; // Furthest body segment from head
            let mut opponent_body_segments: Vec<(u32, u32)> = Vec::new(); // For density calculation

            for dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
                // CRITICAL: Skip dangerous direction if we detected wall collision risk
                if Some(dir) == dangerous_direction {
                    continue;  // Never choose the dangerous direction!
                }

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
                    Some(ObservationItem::SnakeHead(opponent)) => {
                        if opponent.snake_id != self.sdk.get_id() {
                            opponent_head = Some((nx, ny));
                            continue;  // Opponent head - AVOID!
                        }
                    }
                    Some(ObservationItem::SnakeBody(opponent)) => {
                        if opponent.snake_id != self.sdk.get_id() {
                            // Track this as potential tail (furthest from head)
                            if opponent_tail_estimate.is_none() {
                                opponent_tail_estimate = Some((nx, ny));
                            }
                            // Also track for density calculation
                            opponent_body_segments.push((nx, ny));
                            continue;  // Opponent body - AVOID!
                        }
                    }
                    _ => {}
                }

                // Score this move
                let score = self.score_move_with_tail_follow(
                    nx, ny, x, y, dir, current_dir, &food_pos, &opponent_head, &opponent_tail_estimate, &opponent_body_segments, width, height, &body
                );

                // Track best valid move
                if score > best_score {
                    best_score = score;
                    best_direction = Some(dir);
                }
            }



            // If no valid move found, we're trapped - try ANY valid direction
            let final_direction = if let Some(dir) = best_direction {
                dir
            } else {
                // Try all directions including opposite - check opponent too!
                // Also skip dangerous direction if we detected wall collision risk
                let mut found_any = false;
                for try_dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
                    // Skip dangerous direction
                    if Some(try_dir) == dangerous_direction {
                        continue;
                    }
                    let (tx, ty) = Self::next_pos(x, y, try_dir);
                    if Self::is_valid_position(tx, ty, width, height)
                        && !body.contains(tx, ty)
                        && !self.is_blocked_by_opponent(tx, ty) {
                        current_direction = Some(try_dir);
                        found_any = true;
                        break;
                    }
                }
                if found_any {
                    current_direction.unwrap()
                } else {
                    // Truly trapped - try ANY valid direction except dangerous one
                    for try_dir in [Direction::North, Direction::South, Direction::East, Direction::West] {
                        if Some(try_dir) == dangerous_direction {
                            continue;
                        }
                        let (tx, ty) = Self::next_pos(x, y, try_dir);
                        if Self::is_valid_position(tx, ty, width, height) && !body.contains(tx, ty) {
                            current_direction = Some(try_dir);
                            found_any = true;
                            break;
                        }
                    }
                    if found_any {
                        current_direction.unwrap()
                    } else {
                        // No valid move except dangerous one - we're doomed, but try it
                        current_dir_for_scoring
                    }
                }
            };

            current_direction = Some(final_direction);
            self.sdk.set_direction(final_direction);

            // Compute new head position
            let new_head = Self::next_pos(x, y, final_direction);

            self.sdk.move_snake();

            // Update body cache AFTER move (with new length)
            let new_length = self.sdk.get_length();
            body.advance(new_head, new_length);



            self.sdk.sleep_remaining_tick();
        }
    }

    /// Find a safe initial direction that doesn't move toward a wall
    fn find_safe_initial_direction(x: u32, y: u32, width: u32, height: u32) -> Direction {
        // Prefer directions that have more space
        let dist_north = y;
        let dist_south = height - 1 - y;
        let dist_east = width - 1 - x;
        let dist_west = x;
        
        // Find the direction with maximum distance
        if dist_south >= dist_north && dist_south >= dist_east && dist_south >= dist_west {
            Direction::South
        } else if dist_east >= dist_north && dist_east >= dist_west {
            Direction::East
        } else if dist_west >= dist_north {
            Direction::West
        } else {
            Direction::North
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
    /// Simple food scanning - scan nearby area for food
    fn scan_food_nearby(&self, head_x: u32, head_y: u32, radius: u32, body: &BodyCache) -> Option<(u32, u32)> {
        let (width, height) = self.sdk.get_arena_size();

        for dist in 0..=radius {
            let min_x = if head_x >= dist { head_x - dist } else { 0 };
            let max_x = head_x + dist;
            let min_y = if head_y >= dist { head_y - dist } else { 0 };
            let max_y = head_y + dist;

            for y in min_y..=max_y.min(height - 1) {
                for x in min_x..=max_x.min(width - 1) {
                    if body.contains(x, y) {
                        continue;
                    }

                    let obs = self.sdk.observe(x, y);
                    if matches!(obs.item, Some(ObservationItem::Food(_))) {
                        return Some((x, y));
                    }
                }
            }
        }

        None
    }

    /// Score move with opponent tail following bonus
    /// EXPERIMENT 50 baseline - the ONLY thing that works at 7%
    fn score_move_with_tail_follow(
        &self,
        nx: u32, ny: u32, x: u32, y: u32, dir: Direction,
        current_dir: Direction, food_pos: &Option<(u32, u32)>,
        opponent_head: &Option<(u32, u32)>,
        opponent_tail_estimate: &Option<(u32, u32)>,
        opponent_body_segments: &[(u32, u32)],
        width: u32, height: u32,
        body: &BodyCache,
    ) -> i32 {
        let mut score = self.score_move_internal(
            nx, ny, x, y, dir, current_dir, food_pos, opponent_head, width, height, body
        );

        // Tail following bonus (Experiment 50 - proven to work)
        if let Some((tx, ty)) = opponent_tail_estimate {
            let dist_to_tail = Self::manhattan_distance(nx, ny, *tx, *ty);
            if dist_to_tail < 15 {
                let bonus = (15 - dist_to_tail) as i32 * 5;
                score += bonus;
            }
        }

        // EXPERIMENT 78: Opponent Body Density Detection
        // If opponent is "coiled" (high density), be more aggressive
        if opponent_body_segments.len() >= 3 {
            let density = self.calculate_opponent_density(opponent_body_segments);
            
            if density > 0.4 {
                // Opponent is COILED - more aggressive
                // Increase tail following weight
                if let Some((tx, ty)) = opponent_tail_estimate {
                    let dist_to_tail = Self::manhattan_distance(nx, ny, *tx, *ty);
                    if dist_to_tail < 15 {
                        let bonus = (15 - dist_to_tail) as i32 * 3; // Extra bonus
                        score += bonus;
                    }
                }
                // Bonus for moves that further restrict opponent
                score += (density * 30.0) as i32;
            } else if density < 0.2 {
                // Opponent is STRETCHED - more conservative
                // Reduce tail following aggression
                // (just don't add extra bonus, baseline stays)
                // Increase focus on our own safety
                let dist_left = nx as i32;
                let dist_right = width as i32 - 1 - nx as i32;
                let dist_top = ny as i32;
                let dist_bottom = height as i32 - 1 - ny as i32;
                let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
                score += min_wall_dist * 20; // Extra safety bonus
            }
        }

        score
    }

    /// Internal scoring function (used by both score_move and score_move_with_tail_follow)
    fn score_move_internal(
        &self,
        nx: u32, ny: u32, x: u32, y: u32, dir: Direction,
        current_dir: Direction, food_pos: &Option<(u32, u32)>,
        _opponent_head: &Option<(u32, u32)>,
        width: u32, height: u32,
        body: &BodyCache,
    ) -> i32 {
        // CRITICAL: Early return for out-of-bounds positions to prevent overflow
        if !Self::is_valid_position(nx, ny, width, height) {
            return i32::MIN / 2; // Very negative but not MIN to avoid overflow issues
        }

        let mut score = 0i32;

        // Wall distance - important for survival
        let dist_left = nx as i32;
        let dist_right = width as i32 - 1 - nx as i32;
        let dist_top = ny as i32;
        let dist_bottom = height as i32 - 1 - ny as i32;
        let min_wall_dist = dist_left.min(dist_right).min(dist_top).min(dist_bottom);
        score += min_wall_dist * 50;

        // Prefer continuing straight
        if dir == current_dir {
            score += 25;
        }

        // Food attraction - balanced
        if let Some((fx, fy)) = food_pos {
            let current_dist = Self::manhattan_distance(x, y, *fx, *fy);
            let next_dist = Self::manhattan_distance(nx, ny, *fx, *fy);
            let improvement = current_dist as i32 - next_dist as i32;
            score += improvement * 60;

            // Bonus for being close to food
            if next_dist <= 3 {
                score += 120;
            } else if next_dist <= 5 {
                score += 60;
            }
        }

        // Look ahead 1 step (use body cache to skip observe)
        let (nnx, nny) = Self::next_pos(nx, ny, dir);
        if Self::is_valid_position(nnx, nny, width, height) {
            if body.contains(nnx, nny) {
                score -= 50;  // Increased penalty for our body
            } else {
                let obs = self.sdk.observe(nnx, nny);
                match obs.item {
                    Some(ObservationItem::SnakeHead(_)) => {
                        score -= 200;  // HEAVY penalty for opponent head - AVOID!
                    }
                    Some(ObservationItem::SnakeBody(_)) => {
                        score -= 100;  // Heavy penalty for opponent body
                    }
                    _ => { score += 20; }
                }
            }
        } else {
            // Next step would go out of bounds - heavily penalize
            score -= 500;  // Increased penalty for wall
        }

        // Open neighbors bonus (use body cache to skip observe on our body)
        let open_neighbors = self.count_open_neighbors(nx, ny, width, height, body);
        if open_neighbors >= 3 {
            score += 100;  // Increased bonus for open space
        } else if open_neighbors >= 2 {
            score += 50;
        } else if open_neighbors <= 1 {
            score -= 200;  // Heavy penalty for getting trapped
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

    /// Calculate opponent body density
    /// Density = number of segments / area of bounding box
    /// Higher density = more coiled = more vulnerable
    fn calculate_opponent_density(&self, segments: &[(u32, u32)]) -> f32 {
        if segments.is_empty() {
            return 0.0;
        }

        // Find bounding box
        let mut min_x = u32::MAX;
        let mut max_x = u32::MIN;
        let mut min_y = u32::MAX;
        let mut max_y = u32::MIN;

        for &(x, y) in segments {
            if x < min_x { min_x = x; }
            if x > max_x { max_x = x; }
            if y < min_y { min_y = y; }
            if y > max_y { max_y = y; }
        }

        // Calculate area (add 1 to avoid division by zero)
        let width = (max_x - min_x + 1) as f32;
        let height = (max_y - min_y + 1) as f32;
        let area = width * height;

        // Density = segments / area
        if area > 0.0 {
            segments.len() as f32 / area
        } else {
            0.0
        }
    }
}
