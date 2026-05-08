use snake_sdk::{
    get_arena_size, get_current_pos, get_health, get_id, get_length, leap,
    move_snake, observe, set_direction, sleep_remaining_tick, split, speak,
    Direction as SnakeDirection,
};

pub use snake_sdk::{Direction, Observation, ObservationItem};

#[cfg(test)]
pub use snake_sdk::{FoodInfo, SnakeInfo};

/// Trait that abstracts all SDK calls for testability
pub trait Sdk: Send + Sync {
    fn get_arena_size(&self) -> (u32, u32);
    fn get_current_pos(&self) -> (u32, u32);
    fn get_id(&self) -> u32;
    fn get_length(&self) -> u32;
    fn get_health(&self) -> u32;
    fn observe(&self, x: u32, y: u32) -> Observation;
    fn set_direction(&self, direction: Direction);
    fn move_snake(&self);
    fn sleep_remaining_tick(&self);
    fn rand(&self, min: u32, max: u32) -> u32;
    fn leap(&self);
    fn split(&self);
    fn speak(&self, message: &str);
}

/// Real SDK implementation that wraps the snake_sdk
pub struct SdkImpl;

impl Sdk for SdkImpl {
    fn get_arena_size(&self) -> (u32, u32) {
        get_arena_size()
    }

    fn get_current_pos(&self) -> (u32, u32) {
        get_current_pos()
    }

    fn get_id(&self) -> u32 {
        get_id()
    }

    fn get_length(&self) -> u32 {
        get_length()
    }

    fn get_health(&self) -> u32 {
        get_health()
    }

    fn observe(&self, x: u32, y: u32) -> Observation {
        observe(x, y)
    }

    fn set_direction(&self, direction: Direction) {
        let snake_dir = match direction {
            Direction::North => SnakeDirection::North,
            Direction::South => SnakeDirection::South,
            Direction::East => SnakeDirection::East,
            Direction::West => SnakeDirection::West,
        };
        set_direction(snake_dir);
    }

    fn move_snake(&self) {
        move_snake();
    }

    fn sleep_remaining_tick(&self) {
        sleep_remaining_tick();
    }

    fn rand(&self, min: u32, max: u32) -> u32 {
        snake_sdk::rand(min, max)
    }

    fn leap(&self) {
        leap();
    }

    fn split(&self) {
        split();
    }

    fn speak(&self, message: &str) {
        speak(message);
    }
}


