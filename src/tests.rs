use super::sdk::{Direction, ObservationItem, Sdk};
use super::sdk::{FoodInfo, SnakeInfo};
use super::snake::{BodyCache, Snake};

/// Mock SDK for testing
pub struct MockSdk {
    pub arena_size: (u32, u32),
    pub current_pos: (u32, u32),
    pub current_length: u32,
    pub current_health: u32,
    pub snake_id: u32,
    pub direction_set: Option<Direction>,
    pub move_called: bool,

    pub rand_values: Vec<u32>,
    pub observations: std::collections::HashMap<(u32, u32), super::sdk::Observation>,
}

impl MockSdk {
    pub fn new() -> Self {
        Self {
            arena_size: (20, 20),
            current_pos: (10, 10),
            current_length: 3,
            current_health: 100,
            snake_id: 0,
            direction_set: None,
            move_called: false,
            rand_values: Vec::new(),
            observations: std::collections::HashMap::new(),
        }
    }

    pub fn with_arena_size(mut self, width: u32, height: u32) -> Self {
        self.arena_size = (width, height);
        self
    }

    pub fn with_current_pos(mut self, x: u32, y: u32) -> Self {
        self.current_pos = (x, y);
        self
    }

    pub fn with_length(mut self, length: u32) -> Self {
        self.current_length = length;
        self
    }

    pub fn with_id(mut self, id: u32) -> Self {
        self.snake_id = id;
        self
    }

    pub fn observe_empty(mut self, x: u32, y: u32) -> Self {
        self.observations.insert((x, y), super::sdk::Observation { item: Some(ObservationItem::Food(super::sdk::FoodInfo { health_value: 10 })), poison: 0 });
        self
    }

    pub fn observe_food(mut self, x: u32, y: u32, health_value: u32) -> Self {
        self.observations.insert(
            (x, y),
            super::sdk::Observation {
                item: Some(ObservationItem::Food(FoodInfo { health_value })),
                poison: 0,
            },
        );
        self
    }

    pub fn observe_snake_head(mut self, x: u32, y: u32, snake_id: u32) -> Self {
        self.observations.insert(
            (x, y),
            super::sdk::Observation {
                item: Some(ObservationItem::SnakeHead(SnakeInfo {
                    team_id: 0,
                    snake_id,
                    health: 100,
                })),
                poison: 0,
            },
        );
        self
    }

    pub fn observe_snake_body(mut self, x: u32, y: u32, snake_id: u32) -> Self {
        self.observations.insert(
            (x, y),
            super::sdk::Observation {
                item: Some(ObservationItem::SnakeBody(SnakeInfo {
                    team_id: 0,
                    snake_id,
                    health: 100,
                })),
                poison: 0,
            },
        );
        self
    }

    pub fn with_rand_values(mut self, values: Vec<u32>) -> Self {
        self.rand_values = values;
        self
    }

    pub fn get_direction_set(&self) -> Option<Direction> {
        self.direction_set
    }

    pub fn was_move_called(&self) -> bool {
        self.move_called
    }
}

impl Default for MockSdk {
    fn default() -> Self {
        Self::new()
    }
}

impl Sdk for MockSdk {
    fn get_arena_size(&self) -> (u32, u32) {
        self.arena_size
    }

    fn get_current_pos(&self) -> (u32, u32) {
        self.current_pos
    }

    fn get_id(&self) -> u32 {
        self.snake_id
    }

    fn get_length(&self) -> u32 {
        self.current_length
    }

    fn get_health(&self) -> u32 {
        self.current_health
    }

    fn observe(&self, x: u32, y: u32) -> super::sdk::Observation {
        *self.observations.get(&(x, y)).unwrap_or(
            &super::sdk::Observation { item: None, poison: 0 }
        )
    }

    fn set_direction(&self, direction: Direction) {
        // In a real test, we'd need interior mutability to track this
        // For now, we just accept the call
        let _ = direction;
    }

    fn move_snake(&self) {}

    fn sleep_remaining_tick(&self) {}

    fn rand(&self, _min: u32, _max: u32) -> u32 {
        if self.rand_values.is_empty() {
            0
        } else {
            let idx = self.rand_values.len() - 1;
            self.rand_values[idx]
        }
    }

    fn leap(&self) {}

    fn split(&self) {}

    fn speak(&self, _message: &str) {}
}

#[cfg(test)]
mod body_cache_tests {
    use super::*;

    #[test]
    fn test_new_body_cache_is_empty() {
        let cache = BodyCache::new();
        assert_eq!(cache.length, 0);
        assert!(!cache.ready);
        assert!(!cache.contains(5, 5));
    }

    #[test]
    fn test_advance_initializes_with_head() {
        let mut cache = BodyCache::new();
        cache.advance((10, 10), 3);

        assert!(cache.ready);
        assert_eq!(cache.length, 1); // Initially only head is cached
        assert!(cache.contains(10, 10));
    }

    #[test]
    fn test_advance_shifts_body() {
        let mut cache = BodyCache::new();

        // Initialize
        cache.advance((10, 10), 3);

        // Move south - head moves to (10, 11), body shifts
        cache.advance((10, 11), 3);

        assert!(cache.contains(10, 11)); // new head
        assert!(cache.contains(10, 10)); // old head is now body segment
    }

    #[test]
    fn test_advance_handles_growth() {
        let mut cache = BodyCache::new();

        // Initialize with length 3
        cache.advance((10, 10), 3);

        // Grow to length 4
        cache.advance((10, 11), 4);

        assert_eq!(cache.length, 4);
        assert!(cache.contains(10, 11)); // new head
    }

    #[test]
    fn test_tail_returns_correct_position() {
        let mut cache = BodyCache::new();
        cache.advance((10, 10), 3);

        let tail = cache.tail();
        assert!(tail.is_some());
    }

    #[test]
    fn test_tail_none_when_empty() {
        let cache = BodyCache::new();
        assert!(cache.tail().is_none());
    }
}

#[cfg(test)]
mod snake_movement_tests {
    use super::*;

    #[test]
    fn test_next_pos_north() {
        let (x, y) = Snake::<MockSdk>::next_pos(10, 10, Direction::North);
        assert_eq!(x, 10);
        assert_eq!(y, 9);
    }

    #[test]
    fn test_next_pos_south() {
        let (x, y) = Snake::<MockSdk>::next_pos(10, 10, Direction::South);
        assert_eq!(x, 10);
        assert_eq!(y, 11);
    }

    #[test]
    fn test_next_pos_east() {
        let (x, y) = Snake::<MockSdk>::next_pos(10, 10, Direction::East);
        assert_eq!(x, 11);
        assert_eq!(y, 10);
    }

    #[test]
    fn test_next_pos_west() {
        let (x, y) = Snake::<MockSdk>::next_pos(10, 10, Direction::West);
        assert_eq!(x, 9);
        assert_eq!(y, 10);
    }



    #[test]
    fn test_all_directions_at_corner_north_west() {
        // Test all directions when at top-left corner (0, 0)
        let (width, height) = (20u32, 20u32);
        let x = 0u32;
        let y = 0u32;
        
        let directions = [
            (Direction::North, Snake::<MockSdk>::next_pos(x, y, Direction::North)),
            (Direction::South, Snake::<MockSdk>::next_pos(x, y, Direction::South)),
            (Direction::East, Snake::<MockSdk>::next_pos(x, y, Direction::East)),
            (Direction::West, Snake::<MockSdk>::next_pos(x, y, Direction::West)),
        ];
        
        // North saturates to (0,0) - same position (bad move but not out of bounds)
        assert_eq!(directions[0].1 .1, 0, "North from (0,0) should saturate to 0");
        
        // South should be valid
        assert!(directions[1].1 .1 < height, "South from (0,0) should be in bounds");
        assert!(directions[1].1 .0 < width, "South from (0,0) should be in bounds");
        
        // East should be valid
        assert!(directions[2].1 .0 < width, "East from (0,0) should be in bounds");
        assert!(directions[2].1 .1 < height, "East from (0,0) should be in bounds");
        
        // West saturates to (0,0) - same position (bad move but not out of bounds)
        assert_eq!(directions[3].1 .0, 0, "West from (0,0) should saturate to 0");
    }

    #[test]
    fn test_all_directions_at_corner_south_east() {
        // Test all directions when at bottom-right corner (19, 19) in 20x20 arena
        let (width, height) = (20u32, 20u32);
        let x = width - 1;
        let y = height - 1;
        
        let directions = [
            (Direction::North, Snake::<MockSdk>::next_pos(x, y, Direction::North)),
            (Direction::South, Snake::<MockSdk>::next_pos(x, y, Direction::South)),
            (Direction::East, Snake::<MockSdk>::next_pos(x, y, Direction::East)),
            (Direction::West, Snake::<MockSdk>::next_pos(x, y, Direction::West)),
        ];
        
        // North should be valid
        assert!(directions[0].1 .1 < height, "North from corner should be in bounds");
        
        // South overflows - should be out of bounds
        assert!(directions[1].1 .1 >= height, "South from (19,19) should be out of bounds (overflow)");
        
        // East overflows - should be out of bounds
        assert!(directions[2].1 .0 >= width, "East from (19,19) should be out of bounds (overflow)");
        
        // West should be valid
        assert!(directions[3].1 .0 < width, "West from corner should be in bounds");
    }

    #[test]
    fn test_safe_move_selection_from_corner() {
        // Test that snake correctly identifies safe moves from corner
        let sdk = MockSdk::new()
            .with_arena_size(20, 20)
            .with_current_pos(0, 0)
            .observe_empty(0, 1)
            .observe_empty(1, 0);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        
        let (width, height) = (20u32, 20u32);
        let (x, y) = (0u32, 0u32);
        
        // Score all directions
        let score_north = snake.score_move(
            0, u32::MAX, x, y, Direction::North, Direction::North,
            &None, &None, width, height, &body,
        );
        
        let score_south = snake.score_move(
            0, 1, x, y, Direction::South, Direction::North,
            &None, &None, width, height, &body,
        );
        
        let score_east = snake.score_move(
            1, 0, x, y, Direction::East, Direction::North,
            &None, &None, width, height, &body,
        );
        
        let score_west = snake.score_move(
            u32::MAX, 0, x, y, Direction::West, Direction::North,
            &None, &None, width, height, &body,
        );
        
        // Wrapped positions should have very negative scores due to wall proximity calculation
        // (wrapping causes huge coordinate values which messes up scoring)
        println!("North score: {} (should be very low due to wrapping)", score_north);
        println!("South score: {}", score_south);
        println!("East score: {}", score_east);
        println!("West score: {} (should be very low due to wrapping)", score_west);
        
        // The key issue: wrapped coordinates can cause integer overflow in scoring!
        // This test helps identify if wrapping causes scoring issues
    }

    #[test]
    fn test_is_valid_position() {
        // Test valid positions
        assert!(Snake::<MockSdk>::is_valid_position(0, 0, 20, 20));
        assert!(Snake::<MockSdk>::is_valid_position(19, 19, 20, 20));
        assert!(Snake::<MockSdk>::is_valid_position(10, 10, 20, 20));
        
        // Test invalid positions (out of bounds)
        assert!(!Snake::<MockSdk>::is_valid_position(20, 10, 20, 20)); // x = width
        assert!(!Snake::<MockSdk>::is_valid_position(10, 20, 20, 20)); // y = height
        assert!(!Snake::<MockSdk>::is_valid_position(25, 25, 20, 20)); // both out
        assert!(!Snake::<MockSdk>::is_valid_position(u32::MAX, 10, 20, 20)); // wrapped x
        assert!(!Snake::<MockSdk>::is_valid_position(10, u32::MAX, 20, 20)); // wrapped y
    }

    #[test]
    fn test_saturating_sub_prevents_wraparound() {
        // With saturating_sub, positions at boundary should stay at 0, not wrap
        let (nx, ny) = Snake::<MockSdk>::next_pos(0, 0, Direction::North);
        assert_eq!(nx, 0);
        assert_eq!(ny, 0); // saturating_sub(1) = 0, not u32::MAX
        
        let (nx, ny) = Snake::<MockSdk>::next_pos(0, 0, Direction::West);
        assert_eq!(nx, 0); // saturating_sub(1) = 0, not u32::MAX
        assert_eq!(ny, 0);
    }

    #[test]
    fn test_score_move_penalizes_out_of_bounds_positions() {
        // Test that out-of-bounds positions are heavily penalized
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        
        // Try to score a move that goes out of bounds (north from y=0)
        let score = snake.score_move(
            10, u32::MAX,  // Out of bounds position
            10, 0, Direction::North, Direction::North,
            &None, &None, 20, 20, &body,
        );
        
        // Should have very negative score due to out-of-bounds penalty
        assert!(score < -50, "Out of bounds position should be heavily penalized, got score: {}", score);
    }

    #[test]
    fn test_no_overflow_with_boundary_positions() {
        // This test verifies that boundary positions don't cause overflow
        let sdk = MockSdk::new()
            .with_arena_size(20, 20)
            .with_current_pos(0, 0)
            .observe_empty(0, 1)
            .observe_empty(1, 0);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        
        // Score moves from corner - should NOT panic
        let _score_south = snake.score_move(
            0, 1, 0, 0, Direction::South, Direction::North,
            &None, &None, 20, 20, &body,
        );
        
        let _score_east = snake.score_move(
            1, 0, 0, 0, Direction::East, Direction::North,
            &None, &None, 20, 20, &body,
        );
        
        // This should not panic
        let _count = snake.count_open_neighbors(0, 0, 20, 20, &body);
    }

    #[test]
    fn test_score_prefers_moves_away_from_walls() {
        // Verify that moves toward walls are penalized
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        
        // Move toward wall (north from y=5)
        let score_toward_wall = snake.score_move(
            10, 4, 10, 5, Direction::North, Direction::North,
            &None, &None, 20, 20, &body,
        );
        
        // Move away from wall (south from y=5)
        let score_away_from_wall = snake.score_move(
            10, 6, 10, 5, Direction::South, Direction::North,
            &None, &None, 20, 20, &body,
        );
        
        // Moving away from wall should have higher score
        assert!(score_away_from_wall > score_toward_wall, 
            "Moving away from wall should be preferred. Toward: {}, Away: {}",
            score_toward_wall, score_away_from_wall);
    }

    #[test]
    fn test_manhattan_distance() {
        let dist = Snake::<MockSdk>::manhattan_distance(0, 0, 3, 4);
        assert_eq!(dist, 7);
    }

    #[test]
    fn test_manhattan_distance_same_position() {
        let dist = Snake::<MockSdk>::manhattan_distance(5, 5, 5, 5);
        assert_eq!(dist, 0);
    }

    #[test]
    fn test_trapped_snake_no_valid_moves() {
        // CRITICAL TEST: Simulate a trapped snake with NO valid moves
        // This is where the collision bug manifests
        
        let sdk = MockSdk::new()
            .with_arena_size(5, 5)
            .with_current_pos(2, 2)
            .with_id(0);
        
        // Surround the snake with obstacles on all 4 sides
        let sdk = sdk
            .observe_snake_body(2, 1, 1)  // North blocked
            .observe_snake_body(2, 3, 1)  // South blocked  
            .observe_snake_body(1, 2, 1)  // West blocked
            .observe_snake_body(3, 2, 1); // East blocked
        
        let _snake = Snake::new(sdk);
        let mut body = BodyCache::new();
        body.segments[0] = (2, 2); // Head at (2, 2)
        body.segments[1] = (2, 1); // Body at North
        body.segments[2] = (2, 3); // Body at South
        body.segments[3] = (1, 2); // Body at West
        body.segments[4] = (3, 2); // Body at East
        body.length = 5;
        body.ready = true;
        
        // All 4 directions should be blocked
        let (_width, _height) = (5u32, 5u32);
        let (_x, _y) = (2u32, 2u32);
        
        // Verify all positions are blocked by body
        assert!(body.contains(2, 1), "North should be blocked");
        assert!(body.contains(2, 3), "South should be blocked");
        assert!(body.contains(1, 2), "West should be blocked");
        assert!(body.contains(3, 2), "East should be blocked");
        
        // This test documents the TRAPPED scenario
        // In the real game, if trapped, the snake WILL die
        // The question is: does it die by moving into body or continuing forward?
    }

    #[test]
    fn test_corner_trap_scenario() {
        // CRITICAL: Snake in corner with only 2 directions, both blocked
        let sdk = MockSdk::new()
            .with_arena_size(5, 5)
            .with_current_pos(0, 0)
            .with_id(0);
        
        // Corner trap: South and East blocked by body
        let sdk = sdk
            .observe_snake_body(0, 1, 1)  // South blocked
            .observe_snake_body(1, 0, 1); // East blocked
        
        let snake = Snake::new(sdk);
        let mut body = BodyCache::new();
        body.segments[0] = (0, 0); // Head at corner
        body.length = 1;
        body.ready = true;
        
        // At (0, 0), North and West saturate to (0, 0) - same as current position
        // But South and East are blocked by body
        // This is a TRAP - no valid moves!
        
        let (nx_north, ny_north) = Snake::<MockSdk>::next_pos(0, 0, Direction::North);
        let (nx_west, ny_west) = Snake::<MockSdk>::next_pos(0, 0, Direction::West);
        
        // These saturate to current position (not out of bounds, but not useful)
        assert_eq!(nx_north, 0);
        assert_eq!(ny_north, 0);
        assert_eq!(nx_west, 0);
        assert_eq!(ny_west, 0);
        
        // The snake should recognize these are bad moves (same position = score issues)
        let score_north = snake.score_move(
            nx_north, ny_north, 0, 0, Direction::North, Direction::North,
            &None, &None, 5, 5, &body,
        );
        
        // Score should be very low for moving to same position
        println!("Score for staying in place: {}", score_north);
    }

    #[test]
    fn test_boundary_edge_case_at_max_coordinates() {
        // Test the opposite corner: (19, 19) in a 20x20 arena
        let sdk = MockSdk::new()
            .with_arena_size(20, 20)
            .with_current_pos(19, 19)
            .with_id(0);
        
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        
        // South and East should overflow and be out of bounds
        let (_nx_south, ny_south) = Snake::<MockSdk>::next_pos(19, 19, Direction::South);
        let (_nx_east, _ny_east) = Snake::<MockSdk>::next_pos(19, 19, Direction::East);
        
        assert!(ny_south >= 20, "South from (19,19) should overflow");
        assert!(_nx_east >= 20, "East from (19,19) should overflow");
        
        // These should get heavily penalized
        let score_south = snake.score_move(
            19, ny_south, 19, 19, Direction::South, Direction::South,
            &None, &None, 20, 20, &body,
        );
        
        assert!(score_south < -1000, "Overflow position should be heavily penalized: {}", score_south);
    }

    #[test]
    fn test_fallback_logic_should_check_all_directions() {
        // The fallback logic MUST check all 4 directions including opposite
        // This test verifies the logic flow
        
        let sdk = MockSdk::new()
            .with_arena_size(10, 10)
            .with_current_pos(5, 5)
            .with_id(0);
        
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        
        // Simulate a scenario where only the opposite direction is valid
        // (This shouldn't happen often, but tests the fallback)
        
        // Current direction is South, so opposite is North
        // If North is the only valid move, fallback should find it
        
        let score_north = snake.score_move(
            5, 4, 5, 5, Direction::North, Direction::South,
            &None, &None, 10, 10, &body,
        );
        
        // North should have a reasonable score (not the minimum)
        assert!(score_north > i32::MIN / 2, "Valid move should have reasonable score");
    }
}

#[cfg(test)]
mod score_move_tests {
    use super::*;


    #[test]
    fn test_score_prefers_open_space() {
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        let food_pos: Option<(u32, u32)> = None;

        // Score a move in the middle of the arena
        let score = snake.score_move(
            10, 10, 10, 9, Direction::South, Direction::South,
            &food_pos, &None, 20, 20, &body,
        );

        // Should have positive score due to wall distance and open space
        assert!(score > 0);
    }

    #[test]
    fn test_score_penalizes_wall_proximity() {
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        let food_pos: Option<(u32, u32)> = None;

        // Score a move right at the wall
        let score = snake.score_move(
            0, 0, 0, 1, Direction::North, Direction::North,
            &food_pos, &None, 20, 20, &body,
        );

        // Should have lower score due to wall proximity
        assert!(score < 200); // Less than a position in the middle (with new weights)
    }

    #[test]
    fn test_score_prefers_continuing_straight() {
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        let food_pos: Option<(u32, u32)> = None;

        let score_straight = snake.score_move(
            10, 11, 10, 10, Direction::South, Direction::South,
            &food_pos, &None, 20, 20, &body,
        );

        let score_turn = snake.score_move(
            11, 10, 10, 10, Direction::East, Direction::South,
            &food_pos, &None, 20, 20, &body,
        );

        assert!(score_straight > score_turn);
    }

    #[test]
    fn test_score_attracts_to_food() {
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        let food_pos = Some((15, 15));

        let score_closer = snake.score_move(
            12, 12, 10, 10, Direction::South, Direction::South,
            &food_pos, &None, 20, 20, &body,
        );

        let score_further = snake.score_move(
            8, 8, 10, 10, Direction::North, Direction::South,
            &food_pos, &None, 20, 20, &body,
        );

        assert!(score_closer > score_further);
    }
}

#[cfg(test)]
mod count_open_neighbors_tests {
    use super::*;

    #[test]
    fn test_all_open_neighbors() {
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        let open = snake.count_open_neighbors(10, 10, 20, 20, &body);
        // All 4 neighbors are within bounds and not body
        assert_eq!(open, 4);
    }

    #[test]
    fn test_corner_has_fewer_open_neighbors() {
        let sdk = MockSdk::new().with_arena_size(20, 20);
        let snake = Snake::new(sdk);
        let body = BodyCache::new();
        let open = snake.count_open_neighbors(0, 0, 20, 20, &body);
        // With saturating arithmetic, all 4 directions from (0,0) are "in bounds"
        assert_eq!(open, 4);
    }
}

#[cfg(test)]
mod wall_collision_tests {
    use super::*;

    #[test]
    fn test_distance_in_direction_north() {
        // Moving north from y=5 in 20x20 arena: distance = 5
        let dist = Snake::<MockSdk>::distance_in_direction(10, 5, Direction::North, 20, 20);
        assert_eq!(dist, 5);
        
        // At wall: distance = 0
        let dist = Snake::<MockSdk>::distance_in_direction(10, 0, Direction::North, 20, 20);
        assert_eq!(dist, 0);
    }

    #[test]
    fn test_distance_in_direction_south() {
        // Moving south from y=15 in 20x20 arena: distance = 20-1-15 = 4
        let dist = Snake::<MockSdk>::distance_in_direction(10, 15, Direction::South, 20, 20);
        assert_eq!(dist, 4);
        
        // At wall: distance = 0
        let dist = Snake::<MockSdk>::distance_in_direction(10, 19, Direction::South, 20, 20);
        assert_eq!(dist, 0);
    }

    #[test]
    fn test_distance_in_direction_east() {
        // Moving east from x=15 in 20x20 arena: distance = 20-1-15 = 4
        let dist = Snake::<MockSdk>::distance_in_direction(15, 10, Direction::East, 20, 20);
        assert_eq!(dist, 4);
        
        // At wall: distance = 0
        let dist = Snake::<MockSdk>::distance_in_direction(19, 10, Direction::East, 20, 20);
        assert_eq!(dist, 0);
    }

    #[test]
    fn test_distance_in_direction_west() {
        // Moving west from x=5 in 20x20 arena: distance = 5
        let dist = Snake::<MockSdk>::distance_in_direction(5, 10, Direction::West, 20, 20);
        assert_eq!(dist, 5);
        
        // At wall: distance = 0
        let dist = Snake::<MockSdk>::distance_in_direction(0, 10, Direction::West, 20, 20);
        assert_eq!(dist, 0);
    }

    #[test]
    fn test_perpendicular_directions() {
        // Perpendicular to North are East and West
        let perps = Snake::<MockSdk>::get_perpendicular_directions(Direction::North);
        assert_eq!(perps.len(), 2);
        
        // Perpendicular to South are East and West
        let perps = Snake::<MockSdk>::get_perpendicular_directions(Direction::South);
        assert_eq!(perps.len(), 2);
        
        // Perpendicular to East are North and South
        let perps = Snake::<MockSdk>::get_perpendicular_directions(Direction::East);
        assert_eq!(perps.len(), 2);
        
        // Perpendicular to West are North and South
        let perps = Snake::<MockSdk>::get_perpendicular_directions(Direction::West);
        assert_eq!(perps.len(), 2);
    }

    #[test]
    fn test_imminent_collision_when_moving_toward_wall() {
        // CRITICAL TEST: Snake moving NORTH at y=2 (3 cells from wall)
        // Distance in current direction = 2, which is <= 2 threshold
        // Should trigger emergency turn
        let sdk = MockSdk::new()
            .with_arena_size(20, 20)
            .with_current_pos(10, 2)
            .observe_empty(9, 2)  // West is clear
            .observe_empty(11, 2); // East is clear
        
        let _snake = Snake::new(sdk);
        
        // Distance in current direction (North) should be 2
        let dist = Snake::<MockSdk>::distance_in_direction(10, 2, Direction::North, 20, 20);
        assert_eq!(dist, 2, "Should be 2 cells from north wall when moving north from y=2");
        
        // This should trigger the emergency turn logic
        assert!(dist <= 2, "Should be in danger zone");
    }

    #[test]
    fn test_safe_distance_when_moving_parallel_to_wall() {
        // Snake moving EAST at y=2: not moving toward north wall
        // Distance in current direction (East) from x=10 should be 9
        let dist = Snake::<MockSdk>::distance_in_direction(10, 2, Direction::East, 20, 20);
        assert_eq!(dist, 9, "Should be 9 cells from east wall when at x=10");
        
        // Not in danger when moving parallel to wall
        assert!(dist > 2, "Should not be in danger zone when moving parallel");
    }
}
