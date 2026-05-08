mod sdk;
mod snake;

#[cfg(test)]
mod tests;

pub use sdk::{Direction, Observation, ObservationItem, Sdk, SdkImpl};
pub use snake::Snake;

#[cfg(not(test))]
#[no_mangle]
extern "C" fn main() {
    let mut snake = Snake::new(SdkImpl);
    snake.run();
}
